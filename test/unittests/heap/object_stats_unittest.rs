// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/object-stats-unittest.cc

use crate::lib::__hash_table::__Cr_op_ne_T_T_abc4b;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{make_unique_T_712, unique_ptr_e075};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::unordered_set::unordered_set_const_i8_ptr;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    GetBoolAssertionFailureMessage, GetTestTypeId, MakeAndRegisterTestInfo,
};

pub unsafe fn Contains_const_i8_ptr(set: *const unordered_set_const_i8_ptr, needle: *const i8) -> bool {
    __Cr_op_ne_T_T_abc4b::<*const i8, *const i8>(
        unordered_set_const_i8_ptr::find_const(set, &raw const needle),
        unordered_set_const_i8_ptr::__Cr_end_const_f7e45(set),
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectStats_NoClashWithInstanceTypes_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectStats_NoClashWithInstanceTypes_Test_vtable {
    pub destroy: unsafe fn(*mut ObjectStats_NoClashWithInstanceTypes_Test),
    pub delete: unsafe fn(*mut ObjectStats_NoClashWithInstanceTypes_Test),
    pub SetUp: unsafe fn(*mut ObjectStats_NoClashWithInstanceTypes_Test),
    pub TearDown: unsafe fn(*mut ObjectStats_NoClashWithInstanceTypes_Test),
    pub TestBody: unsafe fn(*mut ObjectStats_NoClashWithInstanceTypes_Test),
    pub Setup: unsafe fn(*mut ObjectStats_NoClashWithInstanceTypes_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ObjectStats_NoClashWithInstanceTypes_Test_VTABLE: rt::Const<(
    rt::VTable<ObjectStats_NoClashWithInstanceTypes_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ObjectStats_NoClashWithInstanceTypes_Test_vtable {
        destroy: ObjectStats_NoClashWithInstanceTypes_Test::dtor,
        delete: |p0| unsafe {
            ObjectStats_NoClashWithInstanceTypes_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ObjectStats_NoClashWithInstanceTypes_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ObjectStats_NoClashWithInstanceTypes_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const ObjectStats_NoClashWithInstanceTypes_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut virtual_types = unordered_set_const_i8_ptr::new();
        let _virtual_types = rt::guard(&raw mut virtual_types);
        unordered_set_const_i8_ptr::__Cr_insert_T_c8969(&raw mut virtual_types, &mut c"BYTECODE_HANDLER".as_ptr());
        unordered_set_const_i8_ptr::__Cr_insert_T_c8969(&raw mut virtual_types, &mut c"FOR_TESTING".as_ptr());
        unordered_set_const_i8_ptr::__Cr_insert_T_c8969(&raw mut virtual_types, &mut c"FOR_TESTING_JS".as_ptr());
        unordered_set_const_i8_ptr::__Cr_insert_T_c8969(&raw mut virtual_types, &mut c"BUILTIN".as_ptr());
        unordered_set_const_i8_ptr::__Cr_insert_T_c8969(&raw mut virtual_types, &mut c"REGEXP".as_ptr());
        unordered_set_const_i8_ptr::__Cr_insert_T_c8969(&raw mut virtual_types, &mut c"WASM_FUNCTION".as_ptr());
        unordered_set_const_i8_ptr::__Cr_insert_T_c8969(&raw mut virtual_types, &mut c"WASM_TO_CAPI_FUNCTION".as_ptr());
        unordered_set_const_i8_ptr::__Cr_insert_T_c8969(&raw mut virtual_types, &mut c"WASM_TO_JS_FUNCTION".as_ptr());
        unordered_set_const_i8_ptr::__Cr_insert_T_c8969(&raw mut virtual_types, &mut c"JS_TO_WASM_FUNCTION".as_ptr());
        unordered_set_const_i8_ptr::__Cr_insert_T_c8969(&raw mut virtual_types, &mut c"C_WASM_ENTRY".as_ptr());
        unordered_set_const_i8_ptr::__Cr_insert_T_c8969(&raw mut virtual_types, &mut c"INTERPRETED_FUNCTION".as_ptr());
        unordered_set_const_i8_ptr::__Cr_insert_T_c8969(&raw mut virtual_types, &mut c"BASELINE".as_ptr());
        unordered_set_const_i8_ptr::__Cr_insert_T_c8969(&raw mut virtual_types, &mut c"MAGLEV".as_ptr());
        unordered_set_const_i8_ptr::__Cr_insert_T_c8969(&raw mut virtual_types, &mut c"TURBOFAN_JS".as_ptr());
        unordered_set_const_i8_ptr::__Cr_insert_T_c8969(&raw mut virtual_types, &mut c"WASM_STACK_ENTRY".as_ptr());
        unordered_set_const_i8_ptr::__Cr_insert_T_c8969(
            &raw mut virtual_types,
            &mut c"ARRAY_BOILERPLATE_DESCRIPTION_ELEMENTS_TYPE".as_ptr(),
        );
        unordered_set_const_i8_ptr::__Cr_insert_T_c8969(
            &raw mut virtual_types,
            &mut c"ARRAY_DICTIONARY_ELEMENTS_TYPE".as_ptr(),
        );
        unordered_set_const_i8_ptr::__Cr_insert_T_c8969(&raw mut virtual_types, &mut c"ARRAY_ELEMENTS_TYPE".as_ptr());
        unordered_set_const_i8_ptr::__Cr_insert_T_c8969(
            &raw mut virtual_types,
            &mut c"BOILERPLATE_ELEMENTS_TYPE".as_ptr(),
        );
        unordered_set_const_i8_ptr::__Cr_insert_T_c8969(
            &raw mut virtual_types,
            &mut c"BOILERPLATE_PROPERTY_ARRAY_TYPE".as_ptr(),
        );
        unordered_set_const_i8_ptr::__Cr_insert_T_c8969(
            &raw mut virtual_types,
            &mut c"BOILERPLATE_PROPERTY_DICTIONARY_TYPE".as_ptr(),
        );
        unordered_set_const_i8_ptr::__Cr_insert_T_c8969(
            &raw mut virtual_types,
            &mut c"BYTECODE_ARRAY_CONSTANT_POOL_TYPE".as_ptr(),
        );
        unordered_set_const_i8_ptr::__Cr_insert_T_c8969(
            &raw mut virtual_types,
            &mut c"BYTECODE_ARRAY_HANDLER_TABLE_TYPE".as_ptr(),
        );
        unordered_set_const_i8_ptr::__Cr_insert_T_c8969(&raw mut virtual_types, &mut c"COW_ARRAY_TYPE".as_ptr());
        unordered_set_const_i8_ptr::__Cr_insert_T_c8969(
            &raw mut virtual_types,
            &mut c"DEOPTIMIZATION_DATA_TYPE".as_ptr(),
        );
        unordered_set_const_i8_ptr::__Cr_insert_T_c8969(&raw mut virtual_types, &mut c"DEPENDENT_CODE_TYPE".as_ptr());
        unordered_set_const_i8_ptr::__Cr_insert_T_c8969(
            &raw mut virtual_types,
            &mut c"DEPRECATED_DESCRIPTOR_ARRAY_TYPE".as_ptr(),
        );
        unordered_set_const_i8_ptr::__Cr_insert_T_c8969(&raw mut virtual_types, &mut c"EMBEDDED_OBJECT_TYPE".as_ptr());
        unordered_set_const_i8_ptr::__Cr_insert_T_c8969(&raw mut virtual_types, &mut c"ENUM_KEYS_CACHE_TYPE".as_ptr());
        unordered_set_const_i8_ptr::__Cr_insert_T_c8969(
            &raw mut virtual_types,
            &mut c"ENUM_INDICES_CACHE_TYPE".as_ptr(),
        );
        unordered_set_const_i8_ptr::__Cr_insert_T_c8969(
            &raw mut virtual_types,
            &mut c"FEEDBACK_VECTOR_ENTRY_TYPE".as_ptr(),
        );
        unordered_set_const_i8_ptr::__Cr_insert_T_c8969(
            &raw mut virtual_types,
            &mut c"FEEDBACK_VECTOR_HEADER_TYPE".as_ptr(),
        );
        unordered_set_const_i8_ptr::__Cr_insert_T_c8969(
            &raw mut virtual_types,
            &mut c"FEEDBACK_VECTOR_SLOT_CALL_TYPE".as_ptr(),
        );
        unordered_set_const_i8_ptr::__Cr_insert_T_c8969(
            &raw mut virtual_types,
            &mut c"FEEDBACK_VECTOR_SLOT_CALL_UNUSED_TYPE".as_ptr(),
        );
        unordered_set_const_i8_ptr::__Cr_insert_T_c8969(
            &raw mut virtual_types,
            &mut c"FEEDBACK_VECTOR_SLOT_ENUM_TYPE".as_ptr(),
        );
        unordered_set_const_i8_ptr::__Cr_insert_T_c8969(
            &raw mut virtual_types,
            &mut c"FEEDBACK_VECTOR_SLOT_LOAD_TYPE".as_ptr(),
        );
        unordered_set_const_i8_ptr::__Cr_insert_T_c8969(
            &raw mut virtual_types,
            &mut c"FEEDBACK_VECTOR_SLOT_LOAD_UNUSED_TYPE".as_ptr(),
        );
        unordered_set_const_i8_ptr::__Cr_insert_T_c8969(
            &raw mut virtual_types,
            &mut c"FEEDBACK_VECTOR_SLOT_OTHER_TYPE".as_ptr(),
        );
        unordered_set_const_i8_ptr::__Cr_insert_T_c8969(
            &raw mut virtual_types,
            &mut c"FEEDBACK_VECTOR_SLOT_STORE_TYPE".as_ptr(),
        );
        unordered_set_const_i8_ptr::__Cr_insert_T_c8969(
            &raw mut virtual_types,
            &mut c"FEEDBACK_VECTOR_SLOT_STORE_UNUSED_TYPE".as_ptr(),
        );
        unordered_set_const_i8_ptr::__Cr_insert_T_c8969(
            &raw mut virtual_types,
            &mut c"FUNCTION_TEMPLATE_INFO_ENTRIES_TYPE".as_ptr(),
        );
        unordered_set_const_i8_ptr::__Cr_insert_T_c8969(&raw mut virtual_types, &mut c"GLOBAL_ELEMENTS_TYPE".as_ptr());
        unordered_set_const_i8_ptr::__Cr_insert_T_c8969(
            &raw mut virtual_types,
            &mut c"GLOBAL_PROPERTIES_TYPE".as_ptr(),
        );
        unordered_set_const_i8_ptr::__Cr_insert_T_c8969(
            &raw mut virtual_types,
            &mut c"JS_ARRAY_BOILERPLATE_TYPE".as_ptr(),
        );
        unordered_set_const_i8_ptr::__Cr_insert_T_c8969(
            &raw mut virtual_types,
            &mut c"JS_COLLECTION_TABLE_TYPE".as_ptr(),
        );
        unordered_set_const_i8_ptr::__Cr_insert_T_c8969(
            &raw mut virtual_types,
            &mut c"JS_OBJECT_BOILERPLATE_TYPE".as_ptr(),
        );
        unordered_set_const_i8_ptr::__Cr_insert_T_c8969(
            &raw mut virtual_types,
            &mut c"JS_UNCOMPILED_FUNCTION_TYPE".as_ptr(),
        );
        unordered_set_const_i8_ptr::__Cr_insert_T_c8969(
            &raw mut virtual_types,
            &mut c"MAP_ABANDONED_PROTOTYPE_TYPE".as_ptr(),
        );
        unordered_set_const_i8_ptr::__Cr_insert_T_c8969(&raw mut virtual_types, &mut c"MAP_DEPRECATED_TYPE".as_ptr());
        unordered_set_const_i8_ptr::__Cr_insert_T_c8969(&raw mut virtual_types, &mut c"MAP_DICTIONARY_TYPE".as_ptr());
        unordered_set_const_i8_ptr::__Cr_insert_T_c8969(
            &raw mut virtual_types,
            &mut c"MAP_PROTOTYPE_DICTIONARY_TYPE".as_ptr(),
        );
        unordered_set_const_i8_ptr::__Cr_insert_T_c8969(&raw mut virtual_types, &mut c"MAP_PROTOTYPE_TYPE".as_ptr());
        unordered_set_const_i8_ptr::__Cr_insert_T_c8969(&raw mut virtual_types, &mut c"MAP_STABLE_TYPE".as_ptr());
        unordered_set_const_i8_ptr::__Cr_insert_T_c8969(
            &raw mut virtual_types,
            &mut c"NUMBER_STRING_CACHE_TYPE".as_ptr(),
        );
        unordered_set_const_i8_ptr::__Cr_insert_T_c8969(
            &raw mut virtual_types,
            &mut c"OBJECT_DICTIONARY_ELEMENTS_TYPE".as_ptr(),
        );
        unordered_set_const_i8_ptr::__Cr_insert_T_c8969(&raw mut virtual_types, &mut c"OBJECT_ELEMENTS_TYPE".as_ptr());
        unordered_set_const_i8_ptr::__Cr_insert_T_c8969(
            &raw mut virtual_types,
            &mut c"OBJECT_PROPERTY_ARRAY_TYPE".as_ptr(),
        );
        unordered_set_const_i8_ptr::__Cr_insert_T_c8969(
            &raw mut virtual_types,
            &mut c"OBJECT_PROPERTY_DICTIONARY_TYPE".as_ptr(),
        );
        unordered_set_const_i8_ptr::__Cr_insert_T_c8969(&raw mut virtual_types, &mut c"OBJECT_TO_CODE_TYPE".as_ptr());
        unordered_set_const_i8_ptr::__Cr_insert_T_c8969(
            &raw mut virtual_types,
            &mut c"OPTIMIZED_CODE_LITERALS_TYPE".as_ptr(),
        );
        unordered_set_const_i8_ptr::__Cr_insert_T_c8969(&raw mut virtual_types, &mut c"OTHER_CONTEXT_TYPE".as_ptr());
        unordered_set_const_i8_ptr::__Cr_insert_T_c8969(
            &raw mut virtual_types,
            &mut c"PROTOTYPE_DESCRIPTOR_ARRAY_TYPE".as_ptr(),
        );
        unordered_set_const_i8_ptr::__Cr_insert_T_c8969(
            &raw mut virtual_types,
            &mut c"PROTOTYPE_PROPERTY_ARRAY_TYPE".as_ptr(),
        );
        unordered_set_const_i8_ptr::__Cr_insert_T_c8969(
            &raw mut virtual_types,
            &mut c"PROTOTYPE_PROPERTY_DICTIONARY_TYPE".as_ptr(),
        );
        unordered_set_const_i8_ptr::__Cr_insert_T_c8969(&raw mut virtual_types, &mut c"PROTOTYPE_USERS_TYPE".as_ptr());
        unordered_set_const_i8_ptr::__Cr_insert_T_c8969(
            &raw mut virtual_types,
            &mut c"REGEXP_MULTIPLE_CACHE_TYPE".as_ptr(),
        );
        unordered_set_const_i8_ptr::__Cr_insert_T_c8969(&raw mut virtual_types, &mut c"RELOC_INFO_TYPE".as_ptr());
        unordered_set_const_i8_ptr::__Cr_insert_T_c8969(&raw mut virtual_types, &mut c"RETAINED_MAPS_TYPE".as_ptr());
        unordered_set_const_i8_ptr::__Cr_insert_T_c8969(&raw mut virtual_types, &mut c"SCRIPT_LIST_TYPE".as_ptr());
        unordered_set_const_i8_ptr::__Cr_insert_T_c8969(&raw mut virtual_types, &mut c"SCRIPT_INFOS_TYPE".as_ptr());
        unordered_set_const_i8_ptr::__Cr_insert_T_c8969(
            &raw mut virtual_types,
            &mut c"SCRIPT_SOURCE_EXTERNAL_ONE_BYTE_TYPE".as_ptr(),
        );
        unordered_set_const_i8_ptr::__Cr_insert_T_c8969(
            &raw mut virtual_types,
            &mut c"SCRIPT_SOURCE_EXTERNAL_TWO_BYTE_TYPE".as_ptr(),
        );
        unordered_set_const_i8_ptr::__Cr_insert_T_c8969(
            &raw mut virtual_types,
            &mut c"SCRIPT_SOURCE_NON_EXTERNAL_ONE_BYTE_TYPE".as_ptr(),
        );
        unordered_set_const_i8_ptr::__Cr_insert_T_c8969(
            &raw mut virtual_types,
            &mut c"SCRIPT_SOURCE_NON_EXTERNAL_TWO_BYTE_TYPE".as_ptr(),
        );
        unordered_set_const_i8_ptr::__Cr_insert_T_c8969(
            &raw mut virtual_types,
            &mut c"SERIALIZED_OBJECTS_TYPE".as_ptr(),
        );
        unordered_set_const_i8_ptr::__Cr_insert_T_c8969(
            &raw mut virtual_types,
            &mut c"STRING_SPLIT_CACHE_TYPE".as_ptr(),
        );
        unordered_set_const_i8_ptr::__Cr_insert_T_c8969(
            &raw mut virtual_types,
            &mut c"STRING_EXTERNAL_RESOURCE_ONE_BYTE_TYPE".as_ptr(),
        );
        unordered_set_const_i8_ptr::__Cr_insert_T_c8969(
            &raw mut virtual_types,
            &mut c"STRING_EXTERNAL_RESOURCE_TWO_BYTE_TYPE".as_ptr(),
        );
        unordered_set_const_i8_ptr::__Cr_insert_T_c8969(
            &raw mut virtual_types,
            &mut c"SOURCE_POSITION_TABLE_TYPE".as_ptr(),
        );
        unordered_set_const_i8_ptr::__Cr_insert_T_c8969(
            &raw mut virtual_types,
            &mut c"UNCOMPILED_SHARED_FUNCTION_INFO_TYPE".as_ptr(),
        );
        unordered_set_const_i8_ptr::__Cr_insert_T_c8969(
            &raw mut virtual_types,
            &mut c"WASTED_DESCRIPTOR_ARRAY_DETAILS_TYPE".as_ptr(),
        );
        unordered_set_const_i8_ptr::__Cr_insert_T_c8969(
            &raw mut virtual_types,
            &mut c"WASTED_DESCRIPTOR_ARRAY_VALUES_TYPE".as_ptr(),
        );
        unordered_set_const_i8_ptr::__Cr_insert_T_c8969(
            &raw mut virtual_types,
            &mut c"WEAK_NEW_SPACE_OBJECT_TO_CODE_TYPE".as_ptr(),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"INTERNALIZED_TWO_BYTE_STRING_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"INTERNALIZED_TWO_BYTE_STRING_TYPE\")".as_ptr(),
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
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE\")".as_ptr(),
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
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"INTERNALIZED_ONE_BYTE_STRING_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, basic_string<i8>);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"INTERNALIZED_ONE_BYTE_STRING_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, basic_string<i8>);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_16.live()
                        }),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"UNCACHED_EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_20, basic_string<i8>);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_20.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"UNCACHED_EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE\")"
                                    .as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_20.live()
                        }),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"UNCACHED_EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_24, basic_string<i8>);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_23.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_24.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"UNCACHED_EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE\")"
                                    .as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_24.live()
                        }),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"SEQ_TWO_BYTE_STRING_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_28, basic_string<i8>);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_28.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"SEQ_TWO_BYTE_STRING_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_28.live()
                        }),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"CONS_TWO_BYTE_STRING_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_29, Message);
                    rt::temp!(t_32, basic_string<i8>);
                    rt::temp!(t_31, AssertHelper);
                    Message::ctor(t_29.p());
                    let a_30 = t_29.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_31.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_32.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"CONS_TWO_BYTE_STRING_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_32.live()
                        }),
                    );
                    AssertHelper::op_assign(t_31.live(), a_30);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"EXTERNAL_TWO_BYTE_STRING_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_33, Message);
                    rt::temp!(t_36, basic_string<i8>);
                    rt::temp!(t_35, AssertHelper);
                    Message::ctor(t_33.p());
                    let a_34 = t_33.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_35.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_36.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"EXTERNAL_TWO_BYTE_STRING_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_36.live()
                        }),
                    );
                    AssertHelper::op_assign(t_35.live(), a_34);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"SLICED_TWO_BYTE_STRING_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__10 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_37, Message);
                    rt::temp!(t_40, basic_string<i8>);
                    rt::temp!(t_39, AssertHelper);
                    Message::ctor(t_37.p());
                    let a_38 = t_37.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_39.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_40.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"SLICED_TWO_BYTE_STRING_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_40.live()
                        }),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"THIN_TWO_BYTE_STRING_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__11 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_41, Message);
                    rt::temp!(t_44, basic_string<i8>);
                    rt::temp!(t_43, AssertHelper);
                    Message::ctor(t_41.p());
                    let a_42 = t_41.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_43.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_44.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"THIN_TWO_BYTE_STRING_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_44.live()
                        }),
                    );
                    AssertHelper::op_assign(t_43.live(), a_42);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"SEQ_ONE_BYTE_STRING_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__12 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_45, Message);
                    rt::temp!(t_48, basic_string<i8>);
                    rt::temp!(t_47, AssertHelper);
                    Message::ctor(t_45.p());
                    let a_46 = t_45.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_47.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_48.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"SEQ_ONE_BYTE_STRING_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_48.live()
                        }),
                    );
                    AssertHelper::op_assign(t_47.live(), a_46);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"CONS_ONE_BYTE_STRING_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__13 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_49, Message);
                    rt::temp!(t_52, basic_string<i8>);
                    rt::temp!(t_51, AssertHelper);
                    Message::ctor(t_49.p());
                    let a_50 = t_49.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_51.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_52.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"CONS_ONE_BYTE_STRING_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_52.live()
                        }),
                    );
                    AssertHelper::op_assign(t_51.live(), a_50);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"EXTERNAL_ONE_BYTE_STRING_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__14 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_53, Message);
                    rt::temp!(t_56, basic_string<i8>);
                    rt::temp!(t_55, AssertHelper);
                    Message::ctor(t_53.p());
                    let a_54 = t_53.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_55.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_56.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"EXTERNAL_ONE_BYTE_STRING_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_56.live()
                        }),
                    );
                    AssertHelper::op_assign(t_55.live(), a_54);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"SLICED_ONE_BYTE_STRING_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__15 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_57, Message);
                    rt::temp!(t_60, basic_string<i8>);
                    rt::temp!(t_59, AssertHelper);
                    Message::ctor(t_57.p());
                    let a_58 = t_57.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_59.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_60.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"SLICED_ONE_BYTE_STRING_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_60.live()
                        }),
                    );
                    AssertHelper::op_assign(t_59.live(), a_58);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"THIN_ONE_BYTE_STRING_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__16 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_61, Message);
                    rt::temp!(t_64, basic_string<i8>);
                    rt::temp!(t_63, AssertHelper);
                    Message::ctor(t_61.p());
                    let a_62 = t_61.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_63.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_64.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"THIN_ONE_BYTE_STRING_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_64.live()
                        }),
                    );
                    AssertHelper::op_assign(t_63.live(), a_62);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__17 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_65, Message);
                    rt::temp!(t_68, basic_string<i8>);
                    rt::temp!(t_67, AssertHelper);
                    Message::ctor(t_65.p());
                    let a_66 = t_65.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_67.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_68.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_68.live()
                        }),
                    );
                    AssertHelper::op_assign(t_67.live(), a_66);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__18 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_69, Message);
                    rt::temp!(t_72, basic_string<i8>);
                    rt::temp!(t_71, AssertHelper);
                    Message::ctor(t_69.p());
                    let a_70 = t_69.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_71.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_72.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_72.live()
                        }),
                    );
                    AssertHelper::op_assign(t_71.live(), a_70);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"SHARED_SEQ_TWO_BYTE_STRING_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__19 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_73, Message);
                    rt::temp!(t_76, basic_string<i8>);
                    rt::temp!(t_75, AssertHelper);
                    Message::ctor(t_73.p());
                    let a_74 = t_73.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_75.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_76.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"SHARED_SEQ_TWO_BYTE_STRING_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_76.live()
                        }),
                    );
                    AssertHelper::op_assign(t_75.live(), a_74);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"SHARED_EXTERNAL_TWO_BYTE_STRING_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__20 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_77, Message);
                    rt::temp!(t_80, basic_string<i8>);
                    rt::temp!(t_79, AssertHelper);
                    Message::ctor(t_77.p());
                    let a_78 = t_77.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_79.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_80.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"SHARED_EXTERNAL_TWO_BYTE_STRING_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_80.live()
                        }),
                    );
                    AssertHelper::op_assign(t_79.live(), a_78);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"SHARED_SEQ_ONE_BYTE_STRING_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__21 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_81, Message);
                    rt::temp!(t_84, basic_string<i8>);
                    rt::temp!(t_83, AssertHelper);
                    Message::ctor(t_81.p());
                    let a_82 = t_81.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_83.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_84.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"SHARED_SEQ_ONE_BYTE_STRING_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_84.live()
                        }),
                    );
                    AssertHelper::op_assign(t_83.live(), a_82);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"SHARED_EXTERNAL_ONE_BYTE_STRING_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__22 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_85, Message);
                    rt::temp!(t_88, basic_string<i8>);
                    rt::temp!(t_87, AssertHelper);
                    Message::ctor(t_85.p());
                    let a_86 = t_85.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_87.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_88.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"SHARED_EXTERNAL_ONE_BYTE_STRING_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_88.live()
                        }),
                    );
                    AssertHelper::op_assign(t_87.live(), a_86);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"SHARED_UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__23 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_89, Message);
                    rt::temp!(t_92, basic_string<i8>);
                    rt::temp!(t_91, AssertHelper);
                    Message::ctor(t_89.p());
                    let a_90 = t_89.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_91.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_92.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"SHARED_UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_92.live()
                        }),
                    );
                    AssertHelper::op_assign(t_91.live(), a_90);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"SHARED_UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__24 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_93, Message);
                    rt::temp!(t_96, basic_string<i8>);
                    rt::temp!(t_95, AssertHelper);
                    Message::ctor(t_93.p());
                    let a_94 = t_93.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_95.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_96.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"SHARED_UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_96.live()
                        }),
                    );
                    AssertHelper::op_assign(t_95.live(), a_94);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"SYMBOL_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__25 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_97, Message);
                    rt::temp!(t_100, basic_string<i8>);
                    rt::temp!(t_99, AssertHelper);
                    Message::ctor(t_97.p());
                    let a_98 = t_97.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_99.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_100.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"SYMBOL_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_100.live()
                        }),
                    );
                    AssertHelper::op_assign(t_99.live(), a_98);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"BIG_INT_BASE_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__26 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_101, Message);
                    rt::temp!(t_104, basic_string<i8>);
                    rt::temp!(t_103, AssertHelper);
                    Message::ctor(t_101.p());
                    let a_102 = t_101.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_103.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_104.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"BIG_INT_BASE_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_104.live()
                        }),
                    );
                    AssertHelper::op_assign(t_103.live(), a_102);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"HEAP_NUMBER_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__27 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_105, Message);
                    rt::temp!(t_108, basic_string<i8>);
                    rt::temp!(t_107, AssertHelper);
                    Message::ctor(t_105.p());
                    let a_106 = t_105.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_107.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_108.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"HEAP_NUMBER_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_108.live()
                        }),
                    );
                    AssertHelper::op_assign(t_107.live(), a_106);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"ODDBALL_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__28 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_109, Message);
                    rt::temp!(t_112, basic_string<i8>);
                    rt::temp!(t_111, AssertHelper);
                    Message::ctor(t_109.p());
                    let a_110 = t_109.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_111.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_112.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"ODDBALL_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_112.live()
                        }),
                    );
                    AssertHelper::op_assign(t_111.live(), a_110);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"PROMISE_FULFILL_REACTION_JOB_TASK_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__29 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_113, Message);
                    rt::temp!(t_116, basic_string<i8>);
                    rt::temp!(t_115, AssertHelper);
                    Message::ctor(t_113.p());
                    let a_114 = t_113.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_115.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_116.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"PROMISE_FULFILL_REACTION_JOB_TASK_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_116.live()
                        }),
                    );
                    AssertHelper::op_assign(t_115.live(), a_114);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"PROMISE_REJECT_REACTION_JOB_TASK_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__30 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_117, Message);
                    rt::temp!(t_120, basic_string<i8>);
                    rt::temp!(t_119, AssertHelper);
                    Message::ctor(t_117.p());
                    let a_118 = t_117.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_119.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_120.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"PROMISE_REJECT_REACTION_JOB_TASK_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_120.live()
                        }),
                    );
                    AssertHelper::op_assign(t_119.live(), a_118);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"ASYNC_RESUME_TASK_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__31 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_121, Message);
                    rt::temp!(t_124, basic_string<i8>);
                    rt::temp!(t_123, AssertHelper);
                    Message::ctor(t_121.p());
                    let a_122 = t_121.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_123.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_124.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"ASYNC_RESUME_TASK_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_124.live()
                        }),
                    );
                    AssertHelper::op_assign(t_123.live(), a_122);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"CALLABLE_TASK_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__32 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_125, Message);
                    rt::temp!(t_128, basic_string<i8>);
                    rt::temp!(t_127, AssertHelper);
                    Message::ctor(t_125.p());
                    let a_126 = t_125.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_127.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_128.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"CALLABLE_TASK_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_128.live()
                        }),
                    );
                    AssertHelper::op_assign(t_127.live(), a_126);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"CALLBACK_TASK_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__33 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_129, Message);
                    rt::temp!(t_132, basic_string<i8>);
                    rt::temp!(t_131, AssertHelper);
                    Message::ctor(t_129.p());
                    let a_130 = t_129.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_131.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_132.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"CALLBACK_TASK_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_132.live()
                        }),
                    );
                    AssertHelper::op_assign(t_131.live(), a_130);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"PROMISE_RESOLVE_THENABLE_JOB_TASK_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__34 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_133, Message);
                    rt::temp!(t_136, basic_string<i8>);
                    rt::temp!(t_135, AssertHelper);
                    Message::ctor(t_133.p());
                    let a_134 = t_133.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_135.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_136.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"PROMISE_RESOLVE_THENABLE_JOB_TASK_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_136.live()
                        }),
                    );
                    AssertHelper::op_assign(t_135.live(), a_134);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"LOAD_HANDLER_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__35 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_137, Message);
                    rt::temp!(t_140, basic_string<i8>);
                    rt::temp!(t_139, AssertHelper);
                    Message::ctor(t_137.p());
                    let a_138 = t_137.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_139.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_140.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"LOAD_HANDLER_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_140.live()
                        }),
                    );
                    AssertHelper::op_assign(t_139.live(), a_138);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"STORE_HANDLER_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__36 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_141, Message);
                    rt::temp!(t_144, basic_string<i8>);
                    rt::temp!(t_143, AssertHelper);
                    Message::ctor(t_141.p());
                    let a_142 = t_141.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_143.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_144.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"STORE_HANDLER_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_144.live()
                        }),
                    );
                    AssertHelper::op_assign(t_143.live(), a_142);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"ACCESS_CHECK_INFO_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__37 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_145, Message);
                    rt::temp!(t_148, basic_string<i8>);
                    rt::temp!(t_147, AssertHelper);
                    Message::ctor(t_145.p());
                    let a_146 = t_145.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_147.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_148.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"ACCESS_CHECK_INFO_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_148.live()
                        }),
                    );
                    AssertHelper::op_assign(t_147.live(), a_146);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"ACCESSOR_PAIR_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__38 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_149, Message);
                    rt::temp!(t_152, basic_string<i8>);
                    rt::temp!(t_151, AssertHelper);
                    Message::ctor(t_149.p());
                    let a_150 = t_149.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_151.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_152.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"ACCESSOR_PAIR_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_152.live()
                        }),
                    );
                    AssertHelper::op_assign(t_151.live(), a_150);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"ALIASED_ARGUMENTS_ENTRY_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__39 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_153, Message);
                    rt::temp!(t_156, basic_string<i8>);
                    rt::temp!(t_155, AssertHelper);
                    Message::ctor(t_153.p());
                    let a_154 = t_153.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_155.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_156.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"ALIASED_ARGUMENTS_ENTRY_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_156.live()
                        }),
                    );
                    AssertHelper::op_assign(t_155.live(), a_154);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"ARRAY_BOILERPLATE_DESCRIPTION_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__40 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_157, Message);
                    rt::temp!(t_160, basic_string<i8>);
                    rt::temp!(t_159, AssertHelper);
                    Message::ctor(t_157.p());
                    let a_158 = t_157.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_159.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_160.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"ARRAY_BOILERPLATE_DESCRIPTION_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_160.live()
                        }),
                    );
                    AssertHelper::op_assign(t_159.live(), a_158);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"ASYNC_GENERATOR_REQUEST_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__41 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_161, Message);
                    rt::temp!(t_164, basic_string<i8>);
                    rt::temp!(t_163, AssertHelper);
                    Message::ctor(t_161.p());
                    let a_162 = t_161.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_163.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_164.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"ASYNC_GENERATOR_REQUEST_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_164.live()
                        }),
                    );
                    AssertHelper::op_assign(t_163.live(), a_162);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"BREAK_POINT_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__42 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_165, Message);
                    rt::temp!(t_168, basic_string<i8>);
                    rt::temp!(t_167, AssertHelper);
                    Message::ctor(t_165.p());
                    let a_166 = t_165.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_167.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_168.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"BREAK_POINT_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_168.live()
                        }),
                    );
                    AssertHelper::op_assign(t_167.live(), a_166);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"BREAK_POINT_INFO_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__43 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_169, Message);
                    rt::temp!(t_172, basic_string<i8>);
                    rt::temp!(t_171, AssertHelper);
                    Message::ctor(t_169.p());
                    let a_170 = t_169.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_171.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_172.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"BREAK_POINT_INFO_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_172.live()
                        }),
                    );
                    AssertHelper::op_assign(t_171.live(), a_170);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"BYTECODE_WRAPPER_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__44 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_173, Message);
                    rt::temp!(t_176, basic_string<i8>);
                    rt::temp!(t_175, AssertHelper);
                    Message::ctor(t_173.p());
                    let a_174 = t_173.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_175.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_176.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"BYTECODE_WRAPPER_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_176.live()
                        }),
                    );
                    AssertHelper::op_assign(t_175.live(), a_174);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"CALL_SITE_INFO_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__45 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_177, Message);
                    rt::temp!(t_180, basic_string<i8>);
                    rt::temp!(t_179, AssertHelper);
                    Message::ctor(t_177.p());
                    let a_178 = t_177.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_179.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_180.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"CALL_SITE_INFO_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_180.live()
                        }),
                    );
                    AssertHelper::op_assign(t_179.live(), a_178);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"CLASS_BOILERPLATE_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__46 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_181, Message);
                    rt::temp!(t_184, basic_string<i8>);
                    rt::temp!(t_183, AssertHelper);
                    Message::ctor(t_181.p());
                    let a_182 = t_181.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_183.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_184.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"CLASS_BOILERPLATE_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_184.live()
                        }),
                    );
                    AssertHelper::op_assign(t_183.live(), a_182);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"CLASS_POSITIONS_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__47 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_185, Message);
                    rt::temp!(t_188, basic_string<i8>);
                    rt::temp!(t_187, AssertHelper);
                    Message::ctor(t_185.p());
                    let a_186 = t_185.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_187.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_188.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"CLASS_POSITIONS_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_188.live()
                        }),
                    );
                    AssertHelper::op_assign(t_187.live(), a_186);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"CODE_WRAPPER_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__48 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_189, Message);
                    rt::temp!(t_192, basic_string<i8>);
                    rt::temp!(t_191, AssertHelper);
                    Message::ctor(t_189.p());
                    let a_190 = t_189.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_191.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_192.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"CODE_WRAPPER_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_192.live()
                        }),
                    );
                    AssertHelper::op_assign(t_191.live(), a_190);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"DEBUG_SCRIPT_SCOPE_INFO_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__49 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_193, Message);
                    rt::temp!(t_196, basic_string<i8>);
                    rt::temp!(t_195, AssertHelper);
                    Message::ctor(t_193.p());
                    let a_194 = t_193.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_195.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_196.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"DEBUG_SCRIPT_SCOPE_INFO_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_196.live()
                        }),
                    );
                    AssertHelper::op_assign(t_195.live(), a_194);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"ENUM_CACHE_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__50 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_197, Message);
                    rt::temp!(t_200, basic_string<i8>);
                    rt::temp!(t_199, AssertHelper);
                    Message::ctor(t_197.p());
                    let a_198 = t_197.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_199.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_200.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"ENUM_CACHE_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_200.live()
                        }),
                    );
                    AssertHelper::op_assign(t_199.live(), a_198);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"ERROR_STACK_DATA_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__51 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_201, Message);
                    rt::temp!(t_204, basic_string<i8>);
                    rt::temp!(t_203, AssertHelper);
                    Message::ctor(t_201.p());
                    let a_202 = t_201.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_203.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_204.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"ERROR_STACK_DATA_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_204.live()
                        }),
                    );
                    AssertHelper::op_assign(t_203.live(), a_202);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"FEEDBACK_CELL_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__52 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_205, Message);
                    rt::temp!(t_208, basic_string<i8>);
                    rt::temp!(t_207, AssertHelper);
                    Message::ctor(t_205.p());
                    let a_206 = t_205.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_207.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_208.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"FEEDBACK_CELL_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_208.live()
                        }),
                    );
                    AssertHelper::op_assign(t_207.live(), a_206);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"FOR_IN_ENUMERATOR_HOLDER_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__53 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_209, Message);
                    rt::temp!(t_212, basic_string<i8>);
                    rt::temp!(t_211, AssertHelper);
                    Message::ctor(t_209.p());
                    let a_210 = t_209.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_211.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_212.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"FOR_IN_ENUMERATOR_HOLDER_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_212.live()
                        }),
                    );
                    AssertHelper::op_assign(t_211.live(), a_210);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"FUNCTION_TEMPLATE_RARE_DATA_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__54 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_213, Message);
                    rt::temp!(t_216, basic_string<i8>);
                    rt::temp!(t_215, AssertHelper);
                    Message::ctor(t_213.p());
                    let a_214 = t_213.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_215.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_216.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"FUNCTION_TEMPLATE_RARE_DATA_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_216.live()
                        }),
                    );
                    AssertHelper::op_assign(t_215.live(), a_214);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"MODULE_REQUEST_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__55 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_217, Message);
                    rt::temp!(t_220, basic_string<i8>);
                    rt::temp!(t_219, AssertHelper);
                    Message::ctor(t_217.p());
                    let a_218 = t_217.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_219.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_220.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"MODULE_REQUEST_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_220.live()
                        }),
                    );
                    AssertHelper::op_assign(t_219.live(), a_218);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"PROMISE_CAPABILITY_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__56 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_221, Message);
                    rt::temp!(t_224, basic_string<i8>);
                    rt::temp!(t_223, AssertHelper);
                    Message::ctor(t_221.p());
                    let a_222 = t_221.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_223.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_224.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"PROMISE_CAPABILITY_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_224.live()
                        }),
                    );
                    AssertHelper::op_assign(t_223.live(), a_222);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"PROMISE_REACTION_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__57 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_225, Message);
                    rt::temp!(t_228, basic_string<i8>);
                    rt::temp!(t_227, AssertHelper);
                    Message::ctor(t_225.p());
                    let a_226 = t_225.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_227.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_228.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"PROMISE_REACTION_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_228.live()
                        }),
                    );
                    AssertHelper::op_assign(t_227.live(), a_226);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"PROPERTY_DESCRIPTOR_OBJECT_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__58 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_229, Message);
                    rt::temp!(t_232, basic_string<i8>);
                    rt::temp!(t_231, AssertHelper);
                    Message::ctor(t_229.p());
                    let a_230 = t_229.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_231.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_232.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"PROPERTY_DESCRIPTOR_OBJECT_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_232.live()
                        }),
                    );
                    AssertHelper::op_assign(t_231.live(), a_230);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"PROTOTYPE_INFO_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__59 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_233, Message);
                    rt::temp!(t_236, basic_string<i8>);
                    rt::temp!(t_235, AssertHelper);
                    Message::ctor(t_233.p());
                    let a_234 = t_233.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_235.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_236.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"PROTOTYPE_INFO_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_236.live()
                        }),
                    );
                    AssertHelper::op_assign(t_235.live(), a_234);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"PROTOTYPE_SHARED_CLOSURE_INFO_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__60 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_237, Message);
                    rt::temp!(t_240, basic_string<i8>);
                    rt::temp!(t_239, AssertHelper);
                    Message::ctor(t_237.p());
                    let a_238 = t_237.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_239.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_240.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"PROTOTYPE_SHARED_CLOSURE_INFO_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_240.live()
                        }),
                    );
                    AssertHelper::op_assign(t_239.live(), a_238);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"REG_EXP_BOILERPLATE_DESCRIPTION_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__61 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_241, Message);
                    rt::temp!(t_244, basic_string<i8>);
                    rt::temp!(t_243, AssertHelper);
                    Message::ctor(t_241.p());
                    let a_242 = t_241.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_243.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_244.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"REG_EXP_BOILERPLATE_DESCRIPTION_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_244.live()
                        }),
                    );
                    AssertHelper::op_assign(t_243.live(), a_242);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"REG_EXP_DATA_WRAPPER_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__62 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_245, Message);
                    rt::temp!(t_248, basic_string<i8>);
                    rt::temp!(t_247, AssertHelper);
                    Message::ctor(t_245.p());
                    let a_246 = t_245.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_247.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_248.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"REG_EXP_DATA_WRAPPER_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_248.live()
                        }),
                    );
                    AssertHelper::op_assign(t_247.live(), a_246);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"SCRIPT_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__63 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_249, Message);
                    rt::temp!(t_252, basic_string<i8>);
                    rt::temp!(t_251, AssertHelper);
                    Message::ctor(t_249.p());
                    let a_250 = t_249.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_251.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_252.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"SCRIPT_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_252.live()
                        }),
                    );
                    AssertHelper::op_assign(t_251.live(), a_250);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"SCRIPT_OR_MODULE_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__64 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_253, Message);
                    rt::temp!(t_256, basic_string<i8>);
                    rt::temp!(t_255, AssertHelper);
                    Message::ctor(t_253.p());
                    let a_254 = t_253.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_255.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_256.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"SCRIPT_OR_MODULE_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_256.live()
                        }),
                    );
                    AssertHelper::op_assign(t_255.live(), a_254);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"SOURCE_TEXT_MODULE_INFO_ENTRY_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__65 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_257, Message);
                    rt::temp!(t_260, basic_string<i8>);
                    rt::temp!(t_259, AssertHelper);
                    Message::ctor(t_257.p());
                    let a_258 = t_257.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_259.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_260.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"SOURCE_TEXT_MODULE_INFO_ENTRY_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_260.live()
                        }),
                    );
                    AssertHelper::op_assign(t_259.live(), a_258);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"STACK_FRAME_INFO_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__66 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_261, Message);
                    rt::temp!(t_264, basic_string<i8>);
                    rt::temp!(t_263, AssertHelper);
                    Message::ctor(t_261.p());
                    let a_262 = t_261.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_263.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_264.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"STACK_FRAME_INFO_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_264.live()
                        }),
                    );
                    AssertHelper::op_assign(t_263.live(), a_262);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"STACK_TRACE_INFO_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__67 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_265, Message);
                    rt::temp!(t_268, basic_string<i8>);
                    rt::temp!(t_267, AssertHelper);
                    Message::ctor(t_265.p());
                    let a_266 = t_265.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_267.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_268.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"STACK_TRACE_INFO_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_268.live()
                        }),
                    );
                    AssertHelper::op_assign(t_267.live(), a_266);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"TEMPLATE_OBJECT_DESCRIPTION_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__68 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_269, Message);
                    rt::temp!(t_272, basic_string<i8>);
                    rt::temp!(t_271, AssertHelper);
                    Message::ctor(t_269.p());
                    let a_270 = t_269.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_271.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_272.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"TEMPLATE_OBJECT_DESCRIPTION_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_272.live()
                        }),
                    );
                    AssertHelper::op_assign(t_271.live(), a_270);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"TUPLE2_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__69 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_273, Message);
                    rt::temp!(t_276, basic_string<i8>);
                    rt::temp!(t_275, AssertHelper);
                    Message::ctor(t_273.p());
                    let a_274 = t_273.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_275.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_276.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"TUPLE2_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_276.live()
                        }),
                    );
                    AssertHelper::op_assign(t_275.live(), a_274);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"WASM_EXCEPTION_TAG_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__70 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_277, Message);
                    rt::temp!(t_280, basic_string<i8>);
                    rt::temp!(t_279, AssertHelper);
                    Message::ctor(t_277.p());
                    let a_278 = t_277.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_279.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_280.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"WASM_EXCEPTION_TAG_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_280.live()
                        }),
                    );
                    AssertHelper::op_assign(t_279.live(), a_278);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"UNCOMPILED_DATA_WITH_PREPARSE_DATA_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__71 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_281, Message);
                    rt::temp!(t_284, basic_string<i8>);
                    rt::temp!(t_283, AssertHelper);
                    Message::ctor(t_281.p());
                    let a_282 = t_281.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_283.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_284.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"UNCOMPILED_DATA_WITH_PREPARSE_DATA_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_284.live()
                        }),
                    );
                    AssertHelper::op_assign(t_283.live(), a_282);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"UNCOMPILED_DATA_WITH_PREPARSE_DATA_AND_JOB_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__72 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_285, Message);
                    rt::temp!(t_288, basic_string<i8>);
                    rt::temp!(t_287, AssertHelper);
                    Message::ctor(t_285.p());
                    let a_286 = t_285.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_287.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_288.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"UNCOMPILED_DATA_WITH_PREPARSE_DATA_AND_JOB_TYPE\")"
                                    .as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_288.live()
                        }),
                    );
                    AssertHelper::op_assign(t_287.live(), a_286);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__73 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_289, Message);
                    rt::temp!(t_292, basic_string<i8>);
                    rt::temp!(t_291, AssertHelper);
                    Message::ctor(t_289.p());
                    let a_290 = t_289.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_291.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_292.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_292.live()
                        }),
                    );
                    AssertHelper::op_assign(t_291.live(), a_290);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_WITH_JOB_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__74 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_293, Message);
                    rt::temp!(t_296, basic_string<i8>);
                    rt::temp!(t_295, AssertHelper);
                    Message::ctor(t_293.p());
                    let a_294 = t_293.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_295.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_296.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_WITH_JOB_TYPE\")"
                                    .as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_296.live()
                        }),
                    );
                    AssertHelper::op_assign(t_295.live(), a_294);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"REG_EXP_DATA_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__75 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_297, Message);
                    rt::temp!(t_300, basic_string<i8>);
                    rt::temp!(t_299, AssertHelper);
                    Message::ctor(t_297.p());
                    let a_298 = t_297.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_299.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_300.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"REG_EXP_DATA_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_300.live()
                        }),
                    );
                    AssertHelper::op_assign(t_299.live(), a_298);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"ATOM_REG_EXP_DATA_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__76 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_301, Message);
                    rt::temp!(t_304, basic_string<i8>);
                    rt::temp!(t_303, AssertHelper);
                    Message::ctor(t_301.p());
                    let a_302 = t_301.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_303.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_304.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"ATOM_REG_EXP_DATA_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_304.live()
                        }),
                    );
                    AssertHelper::op_assign(t_303.live(), a_302);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"IR_REG_EXP_DATA_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__77 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_305, Message);
                    rt::temp!(t_308, basic_string<i8>);
                    rt::temp!(t_307, AssertHelper);
                    Message::ctor(t_305.p());
                    let a_306 = t_305.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_307.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_308.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"IR_REG_EXP_DATA_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_308.live()
                        }),
                    );
                    AssertHelper::op_assign(t_307.live(), a_306);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"WASM_FUNCTION_DATA_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__78 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_309, Message);
                    rt::temp!(t_312, basic_string<i8>);
                    rt::temp!(t_311, AssertHelper);
                    Message::ctor(t_309.p());
                    let a_310 = t_309.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_311.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_312.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"WASM_FUNCTION_DATA_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_312.live()
                        }),
                    );
                    AssertHelper::op_assign(t_311.live(), a_310);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"WASM_CAPI_FUNCTION_DATA_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__79 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_313, Message);
                    rt::temp!(t_316, basic_string<i8>);
                    rt::temp!(t_315, AssertHelper);
                    Message::ctor(t_313.p());
                    let a_314 = t_313.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_315.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_316.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"WASM_CAPI_FUNCTION_DATA_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_316.live()
                        }),
                    );
                    AssertHelper::op_assign(t_315.live(), a_314);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"WASM_EXPORTED_FUNCTION_DATA_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__80 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_317, Message);
                    rt::temp!(t_320, basic_string<i8>);
                    rt::temp!(t_319, AssertHelper);
                    Message::ctor(t_317.p());
                    let a_318 = t_317.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_319.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_320.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"WASM_EXPORTED_FUNCTION_DATA_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_320.live()
                        }),
                    );
                    AssertHelper::op_assign(t_319.live(), a_318);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"BYTECODE_ARRAY_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__81 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_321, Message);
                    rt::temp!(t_324, basic_string<i8>);
                    rt::temp!(t_323, AssertHelper);
                    Message::ctor(t_321.p());
                    let a_322 = t_321.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_323.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_324.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"BYTECODE_ARRAY_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_324.live()
                        }),
                    );
                    AssertHelper::op_assign(t_323.live(), a_322);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"CODE_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__82 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_325, Message);
                    rt::temp!(t_328, basic_string<i8>);
                    rt::temp!(t_327, AssertHelper);
                    Message::ctor(t_325.p());
                    let a_326 = t_325.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_327.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_328.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"CODE_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_328.live()
                        }),
                    );
                    AssertHelper::op_assign(t_327.live(), a_326);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"DEBUG_INFO_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__83 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_329, Message);
                    rt::temp!(t_332, basic_string<i8>);
                    rt::temp!(t_331, AssertHelper);
                    Message::ctor(t_329.p());
                    let a_330 = t_329.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_331.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_332.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"DEBUG_INFO_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_332.live()
                        }),
                    );
                    AssertHelper::op_assign(t_331.live(), a_330);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"INTERPRETER_DATA_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__84 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_333, Message);
                    rt::temp!(t_336, basic_string<i8>);
                    rt::temp!(t_335, AssertHelper);
                    Message::ctor(t_333.p());
                    let a_334 = t_333.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_335.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_336.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"INTERPRETER_DATA_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_336.live()
                        }),
                    );
                    AssertHelper::op_assign(t_335.live(), a_334);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"WASM_DISPATCH_TABLE_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__85 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_337, Message);
                    rt::temp!(t_340, basic_string<i8>);
                    rt::temp!(t_339, AssertHelper);
                    Message::ctor(t_337.p());
                    let a_338 = t_337.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_339.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_340.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"WASM_DISPATCH_TABLE_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_340.live()
                        }),
                    );
                    AssertHelper::op_assign(t_339.live(), a_338);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"WASM_INTERNAL_FUNCTION_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__86 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_341, Message);
                    rt::temp!(t_344, basic_string<i8>);
                    rt::temp!(t_343, AssertHelper);
                    Message::ctor(t_341.p());
                    let a_342 = t_341.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_343.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_344.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"WASM_INTERNAL_FUNCTION_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_344.live()
                        }),
                    );
                    AssertHelper::op_assign(t_343.live(), a_342);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"WASM_SUSPENDER_OBJECT_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__87 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_345, Message);
                    rt::temp!(t_348, basic_string<i8>);
                    rt::temp!(t_347, AssertHelper);
                    Message::ctor(t_345.p());
                    let a_346 = t_345.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_347.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_348.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"WASM_SUSPENDER_OBJECT_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_348.live()
                        }),
                    );
                    AssertHelper::op_assign(t_347.live(), a_346);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"WASM_TRUSTED_INSTANCE_DATA_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__88 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_349, Message);
                    rt::temp!(t_352, basic_string<i8>);
                    rt::temp!(t_351, AssertHelper);
                    Message::ctor(t_349.p());
                    let a_350 = t_349.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_351.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_352.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"WASM_TRUSTED_INSTANCE_DATA_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_352.live()
                        }),
                    );
                    AssertHelper::op_assign(t_351.live(), a_350);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"PROTECTED_FIXED_ARRAY_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__89 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_353, Message);
                    rt::temp!(t_356, basic_string<i8>);
                    rt::temp!(t_355, AssertHelper);
                    Message::ctor(t_353.p());
                    let a_354 = t_353.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_355.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_356.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"PROTECTED_FIXED_ARRAY_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_356.live()
                        }),
                    );
                    AssertHelper::op_assign(t_355.live(), a_354);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"PROTECTED_WEAK_FIXED_ARRAY_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__90 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_357, Message);
                    rt::temp!(t_360, basic_string<i8>);
                    rt::temp!(t_359, AssertHelper);
                    Message::ctor(t_357.p());
                    let a_358 = t_357.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_359.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_360.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"PROTECTED_WEAK_FIXED_ARRAY_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_360.live()
                        }),
                    );
                    AssertHelper::op_assign(t_359.live(), a_358);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"TRUSTED_BYTE_ARRAY_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__91 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_361, Message);
                    rt::temp!(t_364, basic_string<i8>);
                    rt::temp!(t_363, AssertHelper);
                    Message::ctor(t_361.p());
                    let a_362 = t_361.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_363.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_364.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"TRUSTED_BYTE_ARRAY_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_364.live()
                        }),
                    );
                    AssertHelper::op_assign(t_363.live(), a_362);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"TRUSTED_FIXED_ARRAY_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__92 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_365, Message);
                    rt::temp!(t_368, basic_string<i8>);
                    rt::temp!(t_367, AssertHelper);
                    Message::ctor(t_365.p());
                    let a_366 = t_365.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_367.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_368.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"TRUSTED_FIXED_ARRAY_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_368.live()
                        }),
                    );
                    AssertHelper::op_assign(t_367.live(), a_366);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"TRUSTED_WEAK_FIXED_ARRAY_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__93 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_369, Message);
                    rt::temp!(t_372, basic_string<i8>);
                    rt::temp!(t_371, AssertHelper);
                    Message::ctor(t_369.p());
                    let a_370 = t_369.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_371.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_372.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"TRUSTED_WEAK_FIXED_ARRAY_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_372.live()
                        }),
                    );
                    AssertHelper::op_assign(t_371.live(), a_370);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"INSTRUCTION_STREAM_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__94 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_373, Message);
                    rt::temp!(t_376, basic_string<i8>);
                    rt::temp!(t_375, AssertHelper);
                    Message::ctor(t_373.p());
                    let a_374 = t_373.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_375.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_376.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"INSTRUCTION_STREAM_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_376.live()
                        }),
                    );
                    AssertHelper::op_assign(t_375.live(), a_374);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"SHARED_FUNCTION_INFO_WRAPPER_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__95 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_377, Message);
                    rt::temp!(t_380, basic_string<i8>);
                    rt::temp!(t_379, AssertHelper);
                    Message::ctor(t_377.p());
                    let a_378 = t_377.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_379.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_380.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"SHARED_FUNCTION_INFO_WRAPPER_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_380.live()
                        }),
                    );
                    AssertHelper::op_assign(t_379.live(), a_378);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"TRUSTED_FOREIGN_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__96 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_381, Message);
                    rt::temp!(t_384, basic_string<i8>);
                    rt::temp!(t_383, AssertHelper);
                    Message::ctor(t_381.p());
                    let a_382 = t_381.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_383.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_384.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"TRUSTED_FOREIGN_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_384.live()
                        }),
                    );
                    AssertHelper::op_assign(t_383.live(), a_382);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"WASM_DISPATCH_TABLE_FOR_IMPORTS_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__97 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_385, Message);
                    rt::temp!(t_388, basic_string<i8>);
                    rt::temp!(t_387, AssertHelper);
                    Message::ctor(t_385.p());
                    let a_386 = t_385.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_387.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_388.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"WASM_DISPATCH_TABLE_FOR_IMPORTS_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_388.live()
                        }),
                    );
                    AssertHelper::op_assign(t_387.live(), a_386);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"WASM_IMPORT_DATA_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__98 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_389, Message);
                    rt::temp!(t_392, basic_string<i8>);
                    rt::temp!(t_391, AssertHelper);
                    Message::ctor(t_389.p());
                    let a_390 = t_389.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_391.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_392.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"WASM_IMPORT_DATA_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_392.live()
                        }),
                    );
                    AssertHelper::op_assign(t_391.live(), a_390);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"MAP_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__99 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_393, Message);
                    rt::temp!(t_396, basic_string<i8>);
                    rt::temp!(t_395, AssertHelper);
                    Message::ctor(t_393.p());
                    let a_394 = t_393.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_395.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_396.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"MAP_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_396.live()
                        }),
                    );
                    AssertHelper::op_assign(t_395.live(), a_394);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"WASM_CUSTOM_MAP_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__100 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_397, Message);
                    rt::temp!(t_400, basic_string<i8>);
                    rt::temp!(t_399, AssertHelper);
                    Message::ctor(t_397.p());
                    let a_398 = t_397.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_399.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_400.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"WASM_CUSTOM_MAP_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_400.live()
                        }),
                    );
                    AssertHelper::op_assign(t_399.live(), a_398);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"FOREIGN_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__101 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_401, Message);
                    rt::temp!(t_404, basic_string<i8>);
                    rt::temp!(t_403, AssertHelper);
                    Message::ctor(t_401.p());
                    let a_402 = t_401.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_403.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_404.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"FOREIGN_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_404.live()
                        }),
                    );
                    AssertHelper::op_assign(t_403.live(), a_402);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"FIXED_ARRAY_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__102 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_405, Message);
                    rt::temp!(t_408, basic_string<i8>);
                    rt::temp!(t_407, AssertHelper);
                    Message::ctor(t_405.p());
                    let a_406 = t_405.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_407.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_408.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"FIXED_ARRAY_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_408.live()
                        }),
                    );
                    AssertHelper::op_assign(t_407.live(), a_406);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"HASH_TABLE_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__103 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_409, Message);
                    rt::temp!(t_412, basic_string<i8>);
                    rt::temp!(t_411, AssertHelper);
                    Message::ctor(t_409.p());
                    let a_410 = t_409.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_411.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_412.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"HASH_TABLE_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_412.live()
                        }),
                    );
                    AssertHelper::op_assign(t_411.live(), a_410);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"EPHEMERON_HASH_TABLE_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__104 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_413, Message);
                    rt::temp!(t_416, basic_string<i8>);
                    rt::temp!(t_415, AssertHelper);
                    Message::ctor(t_413.p());
                    let a_414 = t_413.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_415.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_416.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"EPHEMERON_HASH_TABLE_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_416.live()
                        }),
                    );
                    AssertHelper::op_assign(t_415.live(), a_414);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"GLOBAL_DICTIONARY_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__105 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_417, Message);
                    rt::temp!(t_420, basic_string<i8>);
                    rt::temp!(t_419, AssertHelper);
                    Message::ctor(t_417.p());
                    let a_418 = t_417.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_419.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_420.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"GLOBAL_DICTIONARY_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_420.live()
                        }),
                    );
                    AssertHelper::op_assign(t_419.live(), a_418);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"NAME_DICTIONARY_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__106 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_421, Message);
                    rt::temp!(t_424, basic_string<i8>);
                    rt::temp!(t_423, AssertHelper);
                    Message::ctor(t_421.p());
                    let a_422 = t_421.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_423.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_424.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"NAME_DICTIONARY_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_424.live()
                        }),
                    );
                    AssertHelper::op_assign(t_423.live(), a_422);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"NAME_TO_INDEX_HASH_TABLE_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__107 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_425, Message);
                    rt::temp!(t_428, basic_string<i8>);
                    rt::temp!(t_427, AssertHelper);
                    Message::ctor(t_425.p());
                    let a_426 = t_425.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_427.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_428.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"NAME_TO_INDEX_HASH_TABLE_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_428.live()
                        }),
                    );
                    AssertHelper::op_assign(t_427.live(), a_426);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"NUMBER_DICTIONARY_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__108 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_429, Message);
                    rt::temp!(t_432, basic_string<i8>);
                    rt::temp!(t_431, AssertHelper);
                    Message::ctor(t_429.p());
                    let a_430 = t_429.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_431.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_432.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"NUMBER_DICTIONARY_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_432.live()
                        }),
                    );
                    AssertHelper::op_assign(t_431.live(), a_430);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"REGISTERED_SYMBOL_TABLE_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__109 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_433, Message);
                    rt::temp!(t_436, basic_string<i8>);
                    rt::temp!(t_435, AssertHelper);
                    Message::ctor(t_433.p());
                    let a_434 = t_433.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_435.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_436.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"REGISTERED_SYMBOL_TABLE_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_436.live()
                        }),
                    );
                    AssertHelper::op_assign(t_435.live(), a_434);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"SIMPLE_NAME_DICTIONARY_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__110 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_437, Message);
                    rt::temp!(t_440, basic_string<i8>);
                    rt::temp!(t_439, AssertHelper);
                    Message::ctor(t_437.p());
                    let a_438 = t_437.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_439.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_440.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"SIMPLE_NAME_DICTIONARY_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_440.live()
                        }),
                    );
                    AssertHelper::op_assign(t_439.live(), a_438);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"SIMPLE_NUMBER_DICTIONARY_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__111 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_441, Message);
                    rt::temp!(t_444, basic_string<i8>);
                    rt::temp!(t_443, AssertHelper);
                    Message::ctor(t_441.p());
                    let a_442 = t_441.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_443.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_444.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"SIMPLE_NUMBER_DICTIONARY_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_444.live()
                        }),
                    );
                    AssertHelper::op_assign(t_443.live(), a_442);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"ORDERED_HASH_MAP_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__112 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_445, Message);
                    rt::temp!(t_448, basic_string<i8>);
                    rt::temp!(t_447, AssertHelper);
                    Message::ctor(t_445.p());
                    let a_446 = t_445.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_447.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_448.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"ORDERED_HASH_MAP_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_448.live()
                        }),
                    );
                    AssertHelper::op_assign(t_447.live(), a_446);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"ORDERED_HASH_SET_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__113 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_449, Message);
                    rt::temp!(t_452, basic_string<i8>);
                    rt::temp!(t_451, AssertHelper);
                    Message::ctor(t_449.p());
                    let a_450 = t_449.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_451.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_452.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"ORDERED_HASH_SET_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_452.live()
                        }),
                    );
                    AssertHelper::op_assign(t_451.live(), a_450);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"ORDERED_NAME_DICTIONARY_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__114 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_453, Message);
                    rt::temp!(t_456, basic_string<i8>);
                    rt::temp!(t_455, AssertHelper);
                    Message::ctor(t_453.p());
                    let a_454 = t_453.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_455.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_456.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"ORDERED_NAME_DICTIONARY_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_456.live()
                        }),
                    );
                    AssertHelper::op_assign(t_455.live(), a_454);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"WEAK_FIXED_ARRAY_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__115 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_457, Message);
                    rt::temp!(t_460, basic_string<i8>);
                    rt::temp!(t_459, AssertHelper);
                    Message::ctor(t_457.p());
                    let a_458 = t_457.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_459.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_460.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"WEAK_FIXED_ARRAY_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_460.live()
                        }),
                    );
                    AssertHelper::op_assign(t_459.live(), a_458);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"TRANSITION_ARRAY_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__116 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_461, Message);
                    rt::temp!(t_464, basic_string<i8>);
                    rt::temp!(t_463, AssertHelper);
                    Message::ctor(t_461.p());
                    let a_462 = t_461.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_463.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_464.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"TRANSITION_ARRAY_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_464.live()
                        }),
                    );
                    AssertHelper::op_assign(t_463.live(), a_462);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"BYTE_ARRAY_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__117 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_465, Message);
                    rt::temp!(t_468, basic_string<i8>);
                    rt::temp!(t_467, AssertHelper);
                    Message::ctor(t_465.p());
                    let a_466 = t_465.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_467.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_468.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"BYTE_ARRAY_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_468.live()
                        }),
                    );
                    AssertHelper::op_assign(t_467.live(), a_466);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"CLOSURE_FEEDBACK_CELL_ARRAY_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__118 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_469, Message);
                    rt::temp!(t_472, basic_string<i8>);
                    rt::temp!(t_471, AssertHelper);
                    Message::ctor(t_469.p());
                    let a_470 = t_469.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_471.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_472.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"CLOSURE_FEEDBACK_CELL_ARRAY_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_472.live()
                        }),
                    );
                    AssertHelper::op_assign(t_471.live(), a_470);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"FIXED_DOUBLE_ARRAY_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__119 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_473, Message);
                    rt::temp!(t_476, basic_string<i8>);
                    rt::temp!(t_475, AssertHelper);
                    Message::ctor(t_473.p());
                    let a_474 = t_473.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_475.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_476.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"FIXED_DOUBLE_ARRAY_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_476.live()
                        }),
                    );
                    AssertHelper::op_assign(t_475.live(), a_474);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"OBJECT_BOILERPLATE_DESCRIPTION_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__120 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_477, Message);
                    rt::temp!(t_480, basic_string<i8>);
                    rt::temp!(t_479, AssertHelper);
                    Message::ctor(t_477.p());
                    let a_478 = t_477.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_479.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_480.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"OBJECT_BOILERPLATE_DESCRIPTION_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_480.live()
                        }),
                    );
                    AssertHelper::op_assign(t_479.live(), a_478);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"REG_EXP_MATCH_INFO_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__121 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_481, Message);
                    rt::temp!(t_484, basic_string<i8>);
                    rt::temp!(t_483, AssertHelper);
                    Message::ctor(t_481.p());
                    let a_482 = t_481.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_483.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_484.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"REG_EXP_MATCH_INFO_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_484.live()
                        }),
                    );
                    AssertHelper::op_assign(t_483.live(), a_482);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"SLOPPY_ARGUMENTS_ELEMENTS_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__122 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_485, Message);
                    rt::temp!(t_488, basic_string<i8>);
                    rt::temp!(t_487, AssertHelper);
                    Message::ctor(t_485.p());
                    let a_486 = t_485.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_487.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_488.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"SLOPPY_ARGUMENTS_ELEMENTS_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_488.live()
                        }),
                    );
                    AssertHelper::op_assign(t_487.live(), a_486);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"WEAK_HOMOMORPHIC_FIXED_ARRAY_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__123 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_489, Message);
                    rt::temp!(t_492, basic_string<i8>);
                    rt::temp!(t_491, AssertHelper);
                    Message::ctor(t_489.p());
                    let a_490 = t_489.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_491.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_492.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"WEAK_HOMOMORPHIC_FIXED_ARRAY_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_492.live()
                        }),
                    );
                    AssertHelper::op_assign(t_491.live(), a_490);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"AWAIT_CONTEXT_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__124 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_493, Message);
                    rt::temp!(t_496, basic_string<i8>);
                    rt::temp!(t_495, AssertHelper);
                    Message::ctor(t_493.p());
                    let a_494 = t_493.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_495.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_496.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"AWAIT_CONTEXT_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_496.live()
                        }),
                    );
                    AssertHelper::op_assign(t_495.live(), a_494);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"BLOCK_CONTEXT_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__125 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_497, Message);
                    rt::temp!(t_500, basic_string<i8>);
                    rt::temp!(t_499, AssertHelper);
                    Message::ctor(t_497.p());
                    let a_498 = t_497.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_499.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_500.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"BLOCK_CONTEXT_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_500.live()
                        }),
                    );
                    AssertHelper::op_assign(t_499.live(), a_498);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"CATCH_CONTEXT_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__126 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_501, Message);
                    rt::temp!(t_504, basic_string<i8>);
                    rt::temp!(t_503, AssertHelper);
                    Message::ctor(t_501.p());
                    let a_502 = t_501.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_503.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_504.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"CATCH_CONTEXT_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_504.live()
                        }),
                    );
                    AssertHelper::op_assign(t_503.live(), a_502);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"DEBUG_EVALUATE_CONTEXT_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__127 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_505, Message);
                    rt::temp!(t_508, basic_string<i8>);
                    rt::temp!(t_507, AssertHelper);
                    Message::ctor(t_505.p());
                    let a_506 = t_505.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_507.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_508.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"DEBUG_EVALUATE_CONTEXT_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_508.live()
                        }),
                    );
                    AssertHelper::op_assign(t_507.live(), a_506);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"EVAL_CONTEXT_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__128 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_509, Message);
                    rt::temp!(t_512, basic_string<i8>);
                    rt::temp!(t_511, AssertHelper);
                    Message::ctor(t_509.p());
                    let a_510 = t_509.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_511.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_512.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"EVAL_CONTEXT_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_512.live()
                        }),
                    );
                    AssertHelper::op_assign(t_511.live(), a_510);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"FUNCTION_CONTEXT_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__129 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_513, Message);
                    rt::temp!(t_516, basic_string<i8>);
                    rt::temp!(t_515, AssertHelper);
                    Message::ctor(t_513.p());
                    let a_514 = t_513.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_515.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_516.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"FUNCTION_CONTEXT_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_516.live()
                        }),
                    );
                    AssertHelper::op_assign(t_515.live(), a_514);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"MODULE_CONTEXT_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__130 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_517, Message);
                    rt::temp!(t_520, basic_string<i8>);
                    rt::temp!(t_519, AssertHelper);
                    Message::ctor(t_517.p());
                    let a_518 = t_517.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_519.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_520.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"MODULE_CONTEXT_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_520.live()
                        }),
                    );
                    AssertHelper::op_assign(t_519.live(), a_518);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"NATIVE_CONTEXT_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__131 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_521, Message);
                    rt::temp!(t_524, basic_string<i8>);
                    rt::temp!(t_523, AssertHelper);
                    Message::ctor(t_521.p());
                    let a_522 = t_521.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_523.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_524.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"NATIVE_CONTEXT_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_524.live()
                        }),
                    );
                    AssertHelper::op_assign(t_523.live(), a_522);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"SCRIPT_CONTEXT_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__132 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_525, Message);
                    rt::temp!(t_528, basic_string<i8>);
                    rt::temp!(t_527, AssertHelper);
                    Message::ctor(t_525.p());
                    let a_526 = t_525.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_527.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_528.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"SCRIPT_CONTEXT_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_528.live()
                        }),
                    );
                    AssertHelper::op_assign(t_527.live(), a_526);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"WITH_CONTEXT_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__133 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_529, Message);
                    rt::temp!(t_532, basic_string<i8>);
                    rt::temp!(t_531, AssertHelper);
                    Message::ctor(t_529.p());
                    let a_530 = t_529.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_531.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_532.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"WITH_CONTEXT_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_532.live()
                        }),
                    );
                    AssertHelper::op_assign(t_531.live(), a_530);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"TURBOSHAFT_FLOAT64_RANGE_TYPE_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__134 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_533, Message);
                    rt::temp!(t_536, basic_string<i8>);
                    rt::temp!(t_535, AssertHelper);
                    Message::ctor(t_533.p());
                    let a_534 = t_533.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_535.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_536.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"TURBOSHAFT_FLOAT64_RANGE_TYPE_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_536.live()
                        }),
                    );
                    AssertHelper::op_assign(t_535.live(), a_534);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"TURBOSHAFT_FLOAT64_SET_TYPE_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__135 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_537, Message);
                    rt::temp!(t_540, basic_string<i8>);
                    rt::temp!(t_539, AssertHelper);
                    Message::ctor(t_537.p());
                    let a_538 = t_537.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_539.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_540.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"TURBOSHAFT_FLOAT64_SET_TYPE_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_540.live()
                        }),
                    );
                    AssertHelper::op_assign(t_539.live(), a_538);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"TURBOSHAFT_WORD32_RANGE_TYPE_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__136 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_541, Message);
                    rt::temp!(t_544, basic_string<i8>);
                    rt::temp!(t_543, AssertHelper);
                    Message::ctor(t_541.p());
                    let a_542 = t_541.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_543.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_544.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"TURBOSHAFT_WORD32_RANGE_TYPE_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_544.live()
                        }),
                    );
                    AssertHelper::op_assign(t_543.live(), a_542);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"TURBOSHAFT_WORD32_SET_TYPE_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__137 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_545, Message);
                    rt::temp!(t_548, basic_string<i8>);
                    rt::temp!(t_547, AssertHelper);
                    Message::ctor(t_545.p());
                    let a_546 = t_545.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_547.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_548.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"TURBOSHAFT_WORD32_SET_TYPE_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_548.live()
                        }),
                    );
                    AssertHelper::op_assign(t_547.live(), a_546);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"TURBOSHAFT_WORD64_RANGE_TYPE_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__138 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_549, Message);
                    rt::temp!(t_552, basic_string<i8>);
                    rt::temp!(t_551, AssertHelper);
                    Message::ctor(t_549.p());
                    let a_550 = t_549.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_551.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_552.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"TURBOSHAFT_WORD64_RANGE_TYPE_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_552.live()
                        }),
                    );
                    AssertHelper::op_assign(t_551.live(), a_550);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"TURBOSHAFT_WORD64_SET_TYPE_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__139 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_553, Message);
                    rt::temp!(t_556, basic_string<i8>);
                    rt::temp!(t_555, AssertHelper);
                    Message::ctor(t_553.p());
                    let a_554 = t_553.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_555.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_556.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"TURBOSHAFT_WORD64_SET_TYPE_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_556.live()
                        }),
                    );
                    AssertHelper::op_assign(t_555.live(), a_554);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"TURBOFAN_BITSET_TYPE_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__140 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_557, Message);
                    rt::temp!(t_560, basic_string<i8>);
                    rt::temp!(t_559, AssertHelper);
                    Message::ctor(t_557.p());
                    let a_558 = t_557.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_559.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_560.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"TURBOFAN_BITSET_TYPE_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_560.live()
                        }),
                    );
                    AssertHelper::op_assign(t_559.live(), a_558);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"TURBOFAN_HEAP_CONSTANT_TYPE_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__141 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_561, Message);
                    rt::temp!(t_564, basic_string<i8>);
                    rt::temp!(t_563, AssertHelper);
                    Message::ctor(t_561.p());
                    let a_562 = t_561.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_563.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_564.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"TURBOFAN_HEAP_CONSTANT_TYPE_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_564.live()
                        }),
                    );
                    AssertHelper::op_assign(t_563.live(), a_562);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"TURBOFAN_OTHER_NUMBER_CONSTANT_TYPE_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__142 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_565, Message);
                    rt::temp!(t_568, basic_string<i8>);
                    rt::temp!(t_567, AssertHelper);
                    Message::ctor(t_565.p());
                    let a_566 = t_565.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_567.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_568.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"TURBOFAN_OTHER_NUMBER_CONSTANT_TYPE_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_568.live()
                        }),
                    );
                    AssertHelper::op_assign(t_567.live(), a_566);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"TURBOFAN_RANGE_TYPE_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__143 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_569, Message);
                    rt::temp!(t_572, basic_string<i8>);
                    rt::temp!(t_571, AssertHelper);
                    Message::ctor(t_569.p());
                    let a_570 = t_569.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_571.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_572.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"TURBOFAN_RANGE_TYPE_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_572.live()
                        }),
                    );
                    AssertHelper::op_assign(t_571.live(), a_570);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"TURBOFAN_UNION_TYPE_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__144 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_573, Message);
                    rt::temp!(t_576, basic_string<i8>);
                    rt::temp!(t_575, AssertHelper);
                    Message::ctor(t_573.p());
                    let a_574 = t_573.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_575.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_576.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"TURBOFAN_UNION_TYPE_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_576.live()
                        }),
                    );
                    AssertHelper::op_assign(t_575.live(), a_574);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"SMALL_ORDERED_HASH_MAP_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__145 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_577, Message);
                    rt::temp!(t_580, basic_string<i8>);
                    rt::temp!(t_579, AssertHelper);
                    Message::ctor(t_577.p());
                    let a_578 = t_577.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_579.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_580.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"SMALL_ORDERED_HASH_MAP_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_580.live()
                        }),
                    );
                    AssertHelper::op_assign(t_579.live(), a_578);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"SMALL_ORDERED_HASH_SET_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__146 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_581, Message);
                    rt::temp!(t_584, basic_string<i8>);
                    rt::temp!(t_583, AssertHelper);
                    Message::ctor(t_581.p());
                    let a_582 = t_581.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_583.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_584.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"SMALL_ORDERED_HASH_SET_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_584.live()
                        }),
                    );
                    AssertHelper::op_assign(t_583.live(), a_582);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"SMALL_ORDERED_NAME_DICTIONARY_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__147 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_585, Message);
                    rt::temp!(t_588, basic_string<i8>);
                    rt::temp!(t_587, AssertHelper);
                    Message::ctor(t_585.p());
                    let a_586 = t_585.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_587.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_588.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"SMALL_ORDERED_NAME_DICTIONARY_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_588.live()
                        }),
                    );
                    AssertHelper::op_assign(t_587.live(), a_586);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"FUNCTION_TEMPLATE_INFO_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__148 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_589, Message);
                    rt::temp!(t_592, basic_string<i8>);
                    rt::temp!(t_591, AssertHelper);
                    Message::ctor(t_589.p());
                    let a_590 = t_589.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_591.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_592.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"FUNCTION_TEMPLATE_INFO_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_592.live()
                        }),
                    );
                    AssertHelper::op_assign(t_591.live(), a_590);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"OBJECT_TEMPLATE_INFO_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__149 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_593, Message);
                    rt::temp!(t_596, basic_string<i8>);
                    rt::temp!(t_595, AssertHelper);
                    Message::ctor(t_593.p());
                    let a_594 = t_593.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_595.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_596.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"OBJECT_TEMPLATE_INFO_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_596.live()
                        }),
                    );
                    AssertHelper::op_assign(t_595.live(), a_594);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"DICTIONARY_TEMPLATE_INFO_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__150 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_597, Message);
                    rt::temp!(t_600, basic_string<i8>);
                    rt::temp!(t_599, AssertHelper);
                    Message::ctor(t_597.p());
                    let a_598 = t_597.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_599.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_600.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"DICTIONARY_TEMPLATE_INFO_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_600.live()
                        }),
                    );
                    AssertHelper::op_assign(t_599.live(), a_598);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"SOURCE_TEXT_MODULE_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__151 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_601, Message);
                    rt::temp!(t_604, basic_string<i8>);
                    rt::temp!(t_603, AssertHelper);
                    Message::ctor(t_601.p());
                    let a_602 = t_601.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_603.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_604.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"SOURCE_TEXT_MODULE_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_604.live()
                        }),
                    );
                    AssertHelper::op_assign(t_603.live(), a_602);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"SYNTHETIC_MODULE_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__152 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_605, Message);
                    rt::temp!(t_608, basic_string<i8>);
                    rt::temp!(t_607, AssertHelper);
                    Message::ctor(t_605.p());
                    let a_606 = t_605.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_607.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_608.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"SYNTHETIC_MODULE_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_608.live()
                        }),
                    );
                    AssertHelper::op_assign(t_607.live(), a_606);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"ACCESSOR_INFO_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__153 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_609, Message);
                    rt::temp!(t_612, basic_string<i8>);
                    rt::temp!(t_611, AssertHelper);
                    Message::ctor(t_609.p());
                    let a_610 = t_609.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_611.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_612.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"ACCESSOR_INFO_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_612.live()
                        }),
                    );
                    AssertHelper::op_assign(t_611.live(), a_610);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"ALLOCATION_SITE_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__154 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_613, Message);
                    rt::temp!(t_616, basic_string<i8>);
                    rt::temp!(t_615, AssertHelper);
                    Message::ctor(t_613.p());
                    let a_614 = t_613.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_615.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_616.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"ALLOCATION_SITE_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_616.live()
                        }),
                    );
                    AssertHelper::op_assign(t_615.live(), a_614);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"ARRAY_LIST_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__155 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_617, Message);
                    rt::temp!(t_620, basic_string<i8>);
                    rt::temp!(t_619, AssertHelper);
                    Message::ctor(t_617.p());
                    let a_618 = t_617.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_619.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_620.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"ARRAY_LIST_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_620.live()
                        }),
                    );
                    AssertHelper::op_assign(t_619.live(), a_618);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"CELL_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__156 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_621, Message);
                    rt::temp!(t_624, basic_string<i8>);
                    rt::temp!(t_623, AssertHelper);
                    Message::ctor(t_621.p());
                    let a_622 = t_621.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_623.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_624.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"CELL_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_624.live()
                        }),
                    );
                    AssertHelper::op_assign(t_623.live(), a_622);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"CONTEXT_CELL_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__157 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_625, Message);
                    rt::temp!(t_628, basic_string<i8>);
                    rt::temp!(t_627, AssertHelper);
                    Message::ctor(t_625.p());
                    let a_626 = t_625.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_627.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_628.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"CONTEXT_CELL_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_628.live()
                        }),
                    );
                    AssertHelper::op_assign(t_627.live(), a_626);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"COVERAGE_INFO_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__158 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_629, Message);
                    rt::temp!(t_632, basic_string<i8>);
                    rt::temp!(t_631, AssertHelper);
                    Message::ctor(t_629.p());
                    let a_630 = t_629.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_631.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_632.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"COVERAGE_INFO_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_632.live()
                        }),
                    );
                    AssertHelper::op_assign(t_631.live(), a_630);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"CPP_GCMANAGED_BASE_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__159 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_633, Message);
                    rt::temp!(t_636, basic_string<i8>);
                    rt::temp!(t_635, AssertHelper);
                    Message::ctor(t_633.p());
                    let a_634 = t_633.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_635.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_636.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"CPP_GCMANAGED_BASE_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_636.live()
                        }),
                    );
                    AssertHelper::op_assign(t_635.live(), a_634);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"CPP_HEAP_EXTERNAL_OBJECT_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__160 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_637, Message);
                    rt::temp!(t_640, basic_string<i8>);
                    rt::temp!(t_639, AssertHelper);
                    Message::ctor(t_637.p());
                    let a_638 = t_637.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_639.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_640.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"CPP_HEAP_EXTERNAL_OBJECT_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_640.live()
                        }),
                    );
                    AssertHelper::op_assign(t_639.live(), a_638);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"DESCRIPTOR_ARRAY_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__161 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_641, Message);
                    rt::temp!(t_644, basic_string<i8>);
                    rt::temp!(t_643, AssertHelper);
                    Message::ctor(t_641.p());
                    let a_642 = t_641.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_643.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_644.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"DESCRIPTOR_ARRAY_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_644.live()
                        }),
                    );
                    AssertHelper::op_assign(t_643.live(), a_642);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"DOUBLE_STRING_CACHE_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__162 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_645, Message);
                    rt::temp!(t_648, basic_string<i8>);
                    rt::temp!(t_647, AssertHelper);
                    Message::ctor(t_645.p());
                    let a_646 = t_645.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_647.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_648.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"DOUBLE_STRING_CACHE_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_648.live()
                        }),
                    );
                    AssertHelper::op_assign(t_647.live(), a_646);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"EMBEDDER_DATA_ARRAY_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__163 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_649, Message);
                    rt::temp!(t_652, basic_string<i8>);
                    rt::temp!(t_651, AssertHelper);
                    Message::ctor(t_649.p());
                    let a_650 = t_649.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_651.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_652.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"EMBEDDER_DATA_ARRAY_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_652.live()
                        }),
                    );
                    AssertHelper::op_assign(t_651.live(), a_650);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"FEEDBACK_METADATA_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__164 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_653, Message);
                    rt::temp!(t_656, basic_string<i8>);
                    rt::temp!(t_655, AssertHelper);
                    Message::ctor(t_653.p());
                    let a_654 = t_653.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_655.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_656.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"FEEDBACK_METADATA_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_656.live()
                        }),
                    );
                    AssertHelper::op_assign(t_655.live(), a_654);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"FEEDBACK_VECTOR_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__165 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_657, Message);
                    rt::temp!(t_660, basic_string<i8>);
                    rt::temp!(t_659, AssertHelper);
                    Message::ctor(t_657.p());
                    let a_658 = t_657.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_659.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_660.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"FEEDBACK_VECTOR_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_660.live()
                        }),
                    );
                    AssertHelper::op_assign(t_659.live(), a_658);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"FILLER_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__166 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_661, Message);
                    rt::temp!(t_664, basic_string<i8>);
                    rt::temp!(t_663, AssertHelper);
                    Message::ctor(t_661.p());
                    let a_662 = t_661.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_663.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_664.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"FILLER_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_664.live()
                        }),
                    );
                    AssertHelper::op_assign(t_663.live(), a_662);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"FREE_SPACE_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__167 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_665, Message);
                    rt::temp!(t_668, basic_string<i8>);
                    rt::temp!(t_667, AssertHelper);
                    Message::ctor(t_665.p());
                    let a_666 = t_665.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_667.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_668.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"FREE_SPACE_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_668.live()
                        }),
                    );
                    AssertHelper::op_assign(t_667.live(), a_666);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"HASH_SEED_WRAPPER_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__168 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_669, Message);
                    rt::temp!(t_672, basic_string<i8>);
                    rt::temp!(t_671, AssertHelper);
                    Message::ctor(t_669.p());
                    let a_670 = t_669.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_671.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_672.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"HASH_SEED_WRAPPER_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_672.live()
                        }),
                    );
                    AssertHelper::op_assign(t_671.live(), a_670);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"HOLE_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__169 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_673, Message);
                    rt::temp!(t_676, basic_string<i8>);
                    rt::temp!(t_675, AssertHelper);
                    Message::ctor(t_673.p());
                    let a_674 = t_673.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_675.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_676.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"HOLE_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_676.live()
                        }),
                    );
                    AssertHelper::op_assign(t_675.live(), a_674);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"INTERCEPTOR_INFO_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__170 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_677, Message);
                    rt::temp!(t_680, basic_string<i8>);
                    rt::temp!(t_679, AssertHelper);
                    Message::ctor(t_677.p());
                    let a_678 = t_677.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_679.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_680.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"INTERCEPTOR_INFO_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_680.live()
                        }),
                    );
                    AssertHelper::op_assign(t_679.live(), a_678);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"MEGA_DOM_HANDLER_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__171 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_681, Message);
                    rt::temp!(t_684, basic_string<i8>);
                    rt::temp!(t_683, AssertHelper);
                    Message::ctor(t_681.p());
                    let a_682 = t_681.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_683.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_684.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"MEGA_DOM_HANDLER_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_684.live()
                        }),
                    );
                    AssertHelper::op_assign(t_683.live(), a_682);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"ON_HEAP_BASIC_BLOCK_PROFILER_DATA_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__172 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_685, Message);
                    rt::temp!(t_688, basic_string<i8>);
                    rt::temp!(t_687, AssertHelper);
                    Message::ctor(t_685.p());
                    let a_686 = t_685.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_687.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_688.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"ON_HEAP_BASIC_BLOCK_PROFILER_DATA_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_688.live()
                        }),
                    );
                    AssertHelper::op_assign(t_687.live(), a_686);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"PREPARSE_DATA_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__173 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_689, Message);
                    rt::temp!(t_692, basic_string<i8>);
                    rt::temp!(t_691, AssertHelper);
                    Message::ctor(t_689.p());
                    let a_690 = t_689.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_691.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_692.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"PREPARSE_DATA_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_692.live()
                        }),
                    );
                    AssertHelper::op_assign(t_691.live(), a_690);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"PROPERTY_ARRAY_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__174 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_693, Message);
                    rt::temp!(t_696, basic_string<i8>);
                    rt::temp!(t_695, AssertHelper);
                    Message::ctor(t_693.p());
                    let a_694 = t_693.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_695.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_696.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"PROPERTY_ARRAY_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_696.live()
                        }),
                    );
                    AssertHelper::op_assign(t_695.live(), a_694);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"PROPERTY_CELL_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__175 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_697, Message);
                    rt::temp!(t_700, basic_string<i8>);
                    rt::temp!(t_699, AssertHelper);
                    Message::ctor(t_697.p());
                    let a_698 = t_697.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_699.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_700.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"PROPERTY_CELL_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_700.live()
                        }),
                    );
                    AssertHelper::op_assign(t_699.live(), a_698);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"SCOPE_INFO_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__176 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_701, Message);
                    rt::temp!(t_704, basic_string<i8>);
                    rt::temp!(t_703, AssertHelper);
                    Message::ctor(t_701.p());
                    let a_702 = t_701.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_703.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_704.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"SCOPE_INFO_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_704.live()
                        }),
                    );
                    AssertHelper::op_assign(t_703.live(), a_702);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"SCRIPT_CONTEXT_TABLE_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__177 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_705, Message);
                    rt::temp!(t_708, basic_string<i8>);
                    rt::temp!(t_707, AssertHelper);
                    Message::ctor(t_705.p());
                    let a_706 = t_705.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_707.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_708.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"SCRIPT_CONTEXT_TABLE_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_708.live()
                        }),
                    );
                    AssertHelper::op_assign(t_707.live(), a_706);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"SHARED_FUNCTION_INFO_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__178 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_709, Message);
                    rt::temp!(t_712, basic_string<i8>);
                    rt::temp!(t_711, AssertHelper);
                    Message::ctor(t_709.p());
                    let a_710 = t_709.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_711.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_712.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"SHARED_FUNCTION_INFO_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_712.live()
                        }),
                    );
                    AssertHelper::op_assign(t_711.live(), a_710);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"SORT_STATE_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__179 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_713, Message);
                    rt::temp!(t_716, basic_string<i8>);
                    rt::temp!(t_715, AssertHelper);
                    Message::ctor(t_713.p());
                    let a_714 = t_713.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_715.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_716.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"SORT_STATE_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_716.live()
                        }),
                    );
                    AssertHelper::op_assign(t_715.live(), a_714);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"SWISS_NAME_DICTIONARY_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__180 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_717, Message);
                    rt::temp!(t_720, basic_string<i8>);
                    rt::temp!(t_719, AssertHelper);
                    Message::ctor(t_717.p());
                    let a_718 = t_717.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_719.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_720.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"SWISS_NAME_DICTIONARY_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_720.live()
                        }),
                    );
                    AssertHelper::op_assign(t_719.live(), a_718);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"UNINITIALIZED_HEAP_NUMBER_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__181 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_721, Message);
                    rt::temp!(t_724, basic_string<i8>);
                    rt::temp!(t_723, AssertHelper);
                    Message::ctor(t_721.p());
                    let a_722 = t_721.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_723.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_724.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"UNINITIALIZED_HEAP_NUMBER_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_724.live()
                        }),
                    );
                    AssertHelper::op_assign(t_723.live(), a_722);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"WASM_CONTINUATION_OBJECT_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__182 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_725, Message);
                    rt::temp!(t_728, basic_string<i8>);
                    rt::temp!(t_727, AssertHelper);
                    Message::ctor(t_725.p());
                    let a_726 = t_725.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_727.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_728.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"WASM_CONTINUATION_OBJECT_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_728.live()
                        }),
                    );
                    AssertHelper::op_assign(t_727.live(), a_726);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"WASM_FAST_API_CALL_DATA_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__183 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_729, Message);
                    rt::temp!(t_732, basic_string<i8>);
                    rt::temp!(t_731, AssertHelper);
                    Message::ctor(t_729.p());
                    let a_730 = t_729.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_731.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_732.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"WASM_FAST_API_CALL_DATA_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_732.live()
                        }),
                    );
                    AssertHelper::op_assign(t_731.live(), a_730);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"WASM_FUNC_REF_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__184 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_733, Message);
                    rt::temp!(t_736, basic_string<i8>);
                    rt::temp!(t_735, AssertHelper);
                    Message::ctor(t_733.p());
                    let a_734 = t_733.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_735.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_736.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"WASM_FUNC_REF_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_736.live()
                        }),
                    );
                    AssertHelper::op_assign(t_735.live(), a_734);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"WASM_NULL_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__185 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_737, Message);
                    rt::temp!(t_740, basic_string<i8>);
                    rt::temp!(t_739, AssertHelper);
                    Message::ctor(t_737.p());
                    let a_738 = t_737.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_739.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_740.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"WASM_NULL_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_740.live()
                        }),
                    );
                    AssertHelper::op_assign(t_739.live(), a_738);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"WASM_RESUME_DATA_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__186 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_741, Message);
                    rt::temp!(t_744, basic_string<i8>);
                    rt::temp!(t_743, AssertHelper);
                    Message::ctor(t_741.p());
                    let a_742 = t_741.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_743.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_744.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"WASM_RESUME_DATA_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_744.live()
                        }),
                    );
                    AssertHelper::op_assign(t_743.live(), a_742);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"WASM_STACK_OBJECT_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__187 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_745, Message);
                    rt::temp!(t_748, basic_string<i8>);
                    rt::temp!(t_747, AssertHelper);
                    Message::ctor(t_745.p());
                    let a_746 = t_745.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_747.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_748.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"WASM_STACK_OBJECT_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_748.live()
                        }),
                    );
                    AssertHelper::op_assign(t_747.live(), a_746);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"WASM_STRING_VIEW_ITER_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__188 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_749, Message);
                    rt::temp!(t_752, basic_string<i8>);
                    rt::temp!(t_751, AssertHelper);
                    Message::ctor(t_749.p());
                    let a_750 = t_749.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_751.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_752.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"WASM_STRING_VIEW_ITER_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_752.live()
                        }),
                    );
                    AssertHelper::op_assign(t_751.live(), a_750);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"WASM_TYPE_INFO_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__189 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_753, Message);
                    rt::temp!(t_756, basic_string<i8>);
                    rt::temp!(t_755, AssertHelper);
                    Message::ctor(t_753.p());
                    let a_754 = t_753.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_755.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_756.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"WASM_TYPE_INFO_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_756.live()
                        }),
                    );
                    AssertHelper::op_assign(t_755.live(), a_754);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"WEAK_ARRAY_LIST_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__190 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_757, Message);
                    rt::temp!(t_760, basic_string<i8>);
                    rt::temp!(t_759, AssertHelper);
                    Message::ctor(t_757.p());
                    let a_758 = t_757.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_759.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_760.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"WEAK_ARRAY_LIST_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_760.live()
                        }),
                    );
                    AssertHelper::op_assign(t_759.live(), a_758);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"WEAK_CELL_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__191 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_761, Message);
                    rt::temp!(t_764, basic_string<i8>);
                    rt::temp!(t_763, AssertHelper);
                    Message::ctor(t_761.p());
                    let a_762 = t_761.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_763.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_764.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"WEAK_CELL_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_764.live()
                        }),
                    );
                    AssertHelper::op_assign(t_763.live(), a_762);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"WASM_ARRAY_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__192 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_765, Message);
                    rt::temp!(t_768, basic_string<i8>);
                    rt::temp!(t_767, AssertHelper);
                    Message::ctor(t_765.p());
                    let a_766 = t_765.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_767.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_768.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"WASM_ARRAY_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_768.live()
                        }),
                    );
                    AssertHelper::op_assign(t_767.live(), a_766);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"WASM_STRUCT_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__193 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_769, Message);
                    rt::temp!(t_772, basic_string<i8>);
                    rt::temp!(t_771, AssertHelper);
                    Message::ctor(t_769.p());
                    let a_770 = t_769.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_771.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_772.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"WASM_STRUCT_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_772.live()
                        }),
                    );
                    AssertHelper::op_assign(t_771.live(), a_770);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_PROXY_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__194 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_773, Message);
                    rt::temp!(t_776, basic_string<i8>);
                    rt::temp!(t_775, AssertHelper);
                    Message::ctor(t_773.p());
                    let a_774 = t_773.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_775.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_776.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_PROXY_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_776.live()
                        }),
                    );
                    AssertHelper::op_assign(t_775.live(), a_774);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_OBJECT_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__195 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_777, Message);
                    rt::temp!(t_780, basic_string<i8>);
                    rt::temp!(t_779, AssertHelper);
                    Message::ctor(t_777.p());
                    let a_778 = t_777.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_779.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_780.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_OBJECT_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_780.live()
                        }),
                    );
                    AssertHelper::op_assign(t_779.live(), a_778);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_MODULE_NAMESPACE_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__196 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_781, Message);
                    rt::temp!(t_784, basic_string<i8>);
                    rt::temp!(t_783, AssertHelper);
                    Message::ctor(t_781.p());
                    let a_782 = t_781.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_783.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_784.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_MODULE_NAMESPACE_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_784.live()
                        }),
                    );
                    AssertHelper::op_assign(t_783.live(), a_782);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_DEFERRED_MODULE_NAMESPACE_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__197 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_785, Message);
                    rt::temp!(t_788, basic_string<i8>);
                    rt::temp!(t_787, AssertHelper);
                    Message::ctor(t_785.p());
                    let a_786 = t_785.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_787.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_788.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_DEFERRED_MODULE_NAMESPACE_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_788.live()
                        }),
                    );
                    AssertHelper::op_assign(t_787.live(), a_786);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_GLOBAL_OBJECT_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__198 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_789, Message);
                    rt::temp!(t_792, basic_string<i8>);
                    rt::temp!(t_791, AssertHelper);
                    Message::ctor(t_789.p());
                    let a_790 = t_789.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_791.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_792.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_GLOBAL_OBJECT_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_792.live()
                        }),
                    );
                    AssertHelper::op_assign(t_791.live(), a_790);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_GLOBAL_PROXY_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__199 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_793, Message);
                    rt::temp!(t_796, basic_string<i8>);
                    rt::temp!(t_795, AssertHelper);
                    Message::ctor(t_793.p());
                    let a_794 = t_793.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_795.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_796.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_GLOBAL_PROXY_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_796.live()
                        }),
                    );
                    AssertHelper::op_assign(t_795.live(), a_794);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_SPECIAL_API_OBJECT_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__200 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_797, Message);
                    rt::temp!(t_800, basic_string<i8>);
                    rt::temp!(t_799, AssertHelper);
                    Message::ctor(t_797.p());
                    let a_798 = t_797.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_799.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_800.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_SPECIAL_API_OBJECT_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_800.live()
                        }),
                    );
                    AssertHelper::op_assign(t_799.live(), a_798);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_PRIMITIVE_WRAPPER_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__201 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_801, Message);
                    rt::temp!(t_804, basic_string<i8>);
                    rt::temp!(t_803, AssertHelper);
                    Message::ctor(t_801.p());
                    let a_802 = t_801.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_803.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_804.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_PRIMITIVE_WRAPPER_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_804.live()
                        }),
                    );
                    AssertHelper::op_assign(t_803.live(), a_802);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_API_OBJECT_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__202 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_805, Message);
                    rt::temp!(t_808, basic_string<i8>);
                    rt::temp!(t_807, AssertHelper);
                    Message::ctor(t_805.p());
                    let a_806 = t_805.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_807.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_808.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_API_OBJECT_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_808.live()
                        }),
                    );
                    AssertHelper::op_assign(t_807.live(), a_806);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_LAST_DUMMY_API_OBJECT_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__203 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_809, Message);
                    rt::temp!(t_812, basic_string<i8>);
                    rt::temp!(t_811, AssertHelper);
                    Message::ctor(t_809.p());
                    let a_810 = t_809.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_811.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_812.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_LAST_DUMMY_API_OBJECT_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_812.live()
                        }),
                    );
                    AssertHelper::op_assign(t_811.live(), a_810);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_DATA_VIEW_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__204 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_813, Message);
                    rt::temp!(t_816, basic_string<i8>);
                    rt::temp!(t_815, AssertHelper);
                    Message::ctor(t_813.p());
                    let a_814 = t_813.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_815.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_816.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_DATA_VIEW_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_816.live()
                        }),
                    );
                    AssertHelper::op_assign(t_815.live(), a_814);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_RAB_GSAB_DATA_VIEW_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__205 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_817, Message);
                    rt::temp!(t_820, basic_string<i8>);
                    rt::temp!(t_819, AssertHelper);
                    Message::ctor(t_817.p());
                    let a_818 = t_817.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_819.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_820.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_RAB_GSAB_DATA_VIEW_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_820.live()
                        }),
                    );
                    AssertHelper::op_assign(t_819.live(), a_818);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_TYPED_ARRAY_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__206 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_821, Message);
                    rt::temp!(t_824, basic_string<i8>);
                    rt::temp!(t_823, AssertHelper);
                    Message::ctor(t_821.p());
                    let a_822 = t_821.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_823.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_824.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_TYPED_ARRAY_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_824.live()
                        }),
                    );
                    AssertHelper::op_assign(t_823.live(), a_822);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_DETACHED_TYPED_ARRAY_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__207 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_825, Message);
                    rt::temp!(t_828, basic_string<i8>);
                    rt::temp!(t_827, AssertHelper);
                    Message::ctor(t_825.p());
                    let a_826 = t_825.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_827.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_828.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_DETACHED_TYPED_ARRAY_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_828.live()
                        }),
                    );
                    AssertHelper::op_assign(t_827.live(), a_826);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_ARRAY_BUFFER_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__208 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_829, Message);
                    rt::temp!(t_832, basic_string<i8>);
                    rt::temp!(t_831, AssertHelper);
                    Message::ctor(t_829.p());
                    let a_830 = t_829.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_831.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_832.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_ARRAY_BUFFER_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_832.live()
                        }),
                    );
                    AssertHelper::op_assign(t_831.live(), a_830);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_FUNCTION_WITHOUT_PROTOTYPE_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__209 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_833, Message);
                    rt::temp!(t_836, basic_string<i8>);
                    rt::temp!(t_835, AssertHelper);
                    Message::ctor(t_833.p());
                    let a_834 = t_833.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_835.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_836.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_FUNCTION_WITHOUT_PROTOTYPE_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_836.live()
                        }),
                    );
                    AssertHelper::op_assign(t_835.live(), a_834);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_FUNCTION_WITH_PROTOTYPE_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__210 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_837, Message);
                    rt::temp!(t_840, basic_string<i8>);
                    rt::temp!(t_839, AssertHelper);
                    Message::ctor(t_837.p());
                    let a_838 = t_837.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_839.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_840.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_FUNCTION_WITH_PROTOTYPE_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_840.live()
                        }),
                    );
                    AssertHelper::op_assign(t_839.live(), a_838);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"BIGINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__211 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_841, Message);
                    rt::temp!(t_844, basic_string<i8>);
                    rt::temp!(t_843, AssertHelper);
                    Message::ctor(t_841.p());
                    let a_842 = t_841.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_843.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_844.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"BIGINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_844.live()
                        }),
                    );
                    AssertHelper::op_assign(t_843.live(), a_842);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"BIGUINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__212 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_845, Message);
                    rt::temp!(t_848, basic_string<i8>);
                    rt::temp!(t_847, AssertHelper);
                    Message::ctor(t_845.p());
                    let a_846 = t_845.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_847.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_848.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"BIGUINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_848.live()
                        }),
                    );
                    AssertHelper::op_assign(t_847.live(), a_846);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"FLOAT16_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__213 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_849, Message);
                    rt::temp!(t_852, basic_string<i8>);
                    rt::temp!(t_851, AssertHelper);
                    Message::ctor(t_849.p());
                    let a_850 = t_849.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_851.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_852.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"FLOAT16_TYPED_ARRAY_CONSTRUCTOR_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_852.live()
                        }),
                    );
                    AssertHelper::op_assign(t_851.live(), a_850);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"FLOAT32_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__214 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_853, Message);
                    rt::temp!(t_856, basic_string<i8>);
                    rt::temp!(t_855, AssertHelper);
                    Message::ctor(t_853.p());
                    let a_854 = t_853.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_855.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_856.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"FLOAT32_TYPED_ARRAY_CONSTRUCTOR_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_856.live()
                        }),
                    );
                    AssertHelper::op_assign(t_855.live(), a_854);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"FLOAT64_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__215 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_857, Message);
                    rt::temp!(t_860, basic_string<i8>);
                    rt::temp!(t_859, AssertHelper);
                    Message::ctor(t_857.p());
                    let a_858 = t_857.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_859.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_860.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"FLOAT64_TYPED_ARRAY_CONSTRUCTOR_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_860.live()
                        }),
                    );
                    AssertHelper::op_assign(t_859.live(), a_858);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"INT16_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__216 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_861, Message);
                    rt::temp!(t_864, basic_string<i8>);
                    rt::temp!(t_863, AssertHelper);
                    Message::ctor(t_861.p());
                    let a_862 = t_861.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_863.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_864.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"INT16_TYPED_ARRAY_CONSTRUCTOR_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_864.live()
                        }),
                    );
                    AssertHelper::op_assign(t_863.live(), a_862);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"INT32_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__217 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_865, Message);
                    rt::temp!(t_868, basic_string<i8>);
                    rt::temp!(t_867, AssertHelper);
                    Message::ctor(t_865.p());
                    let a_866 = t_865.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_867.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_868.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"INT32_TYPED_ARRAY_CONSTRUCTOR_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_868.live()
                        }),
                    );
                    AssertHelper::op_assign(t_867.live(), a_866);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"INT8_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__218 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_869, Message);
                    rt::temp!(t_872, basic_string<i8>);
                    rt::temp!(t_871, AssertHelper);
                    Message::ctor(t_869.p());
                    let a_870 = t_869.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_871.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_872.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"INT8_TYPED_ARRAY_CONSTRUCTOR_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_872.live()
                        }),
                    );
                    AssertHelper::op_assign(t_871.live(), a_870);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"UINT16_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__219 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_873, Message);
                    rt::temp!(t_876, basic_string<i8>);
                    rt::temp!(t_875, AssertHelper);
                    Message::ctor(t_873.p());
                    let a_874 = t_873.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_875.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_876.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"UINT16_TYPED_ARRAY_CONSTRUCTOR_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_876.live()
                        }),
                    );
                    AssertHelper::op_assign(t_875.live(), a_874);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"UINT32_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__220 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_877, Message);
                    rt::temp!(t_880, basic_string<i8>);
                    rt::temp!(t_879, AssertHelper);
                    Message::ctor(t_877.p());
                    let a_878 = t_877.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_879.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_880.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"UINT32_TYPED_ARRAY_CONSTRUCTOR_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_880.live()
                        }),
                    );
                    AssertHelper::op_assign(t_879.live(), a_878);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"UINT8_CLAMPED_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__221 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_881, Message);
                    rt::temp!(t_884, basic_string<i8>);
                    rt::temp!(t_883, AssertHelper);
                    Message::ctor(t_881.p());
                    let a_882 = t_881.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_883.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_884.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"UINT8_CLAMPED_TYPED_ARRAY_CONSTRUCTOR_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_884.live()
                        }),
                    );
                    AssertHelper::op_assign(t_883.live(), a_882);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"UINT8_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__222 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_885, Message);
                    rt::temp!(t_888, basic_string<i8>);
                    rt::temp!(t_887, AssertHelper);
                    Message::ctor(t_885.p());
                    let a_886 = t_885.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_887.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_888.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"UINT8_TYPED_ARRAY_CONSTRUCTOR_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_888.live()
                        }),
                    );
                    AssertHelper::op_assign(t_887.live(), a_886);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__223 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_889, Message);
                    rt::temp!(t_892, basic_string<i8>);
                    rt::temp!(t_891, AssertHelper);
                    Message::ctor(t_889.p());
                    let a_890 = t_889.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_891.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_892.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_ARRAY_CONSTRUCTOR_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_892.live()
                        }),
                    );
                    AssertHelper::op_assign(t_891.live(), a_890);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_PROMISE_CONSTRUCTOR_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__224 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_893, Message);
                    rt::temp!(t_896, basic_string<i8>);
                    rt::temp!(t_895, AssertHelper);
                    Message::ctor(t_893.p());
                    let a_894 = t_893.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_895.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_896.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_PROMISE_CONSTRUCTOR_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_896.live()
                        }),
                    );
                    AssertHelper::op_assign(t_895.live(), a_894);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_REG_EXP_CONSTRUCTOR_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__225 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_897, Message);
                    rt::temp!(t_900, basic_string<i8>);
                    rt::temp!(t_899, AssertHelper);
                    Message::ctor(t_897.p());
                    let a_898 = t_897.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_899.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_900.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_REG_EXP_CONSTRUCTOR_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_900.live()
                        }),
                    );
                    AssertHelper::op_assign(t_899.live(), a_898);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_CLASS_CONSTRUCTOR_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__226 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_901, Message);
                    rt::temp!(t_904, basic_string<i8>);
                    rt::temp!(t_903, AssertHelper);
                    Message::ctor(t_901.p());
                    let a_902 = t_901.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_903.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_904.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_CLASS_CONSTRUCTOR_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_904.live()
                        }),
                    );
                    AssertHelper::op_assign(t_903.live(), a_902);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_BOUND_FUNCTION_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__227 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_905, Message);
                    rt::temp!(t_908, basic_string<i8>);
                    rt::temp!(t_907, AssertHelper);
                    Message::ctor(t_905.p());
                    let a_906 = t_905.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_907.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_908.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_BOUND_FUNCTION_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_908.live()
                        }),
                    );
                    AssertHelper::op_assign(t_907.live(), a_906);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_WRAPPED_FUNCTION_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__228 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_909, Message);
                    rt::temp!(t_912, basic_string<i8>);
                    rt::temp!(t_911, AssertHelper);
                    Message::ctor(t_909.p());
                    let a_910 = t_909.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_911.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_912.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_WRAPPED_FUNCTION_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_912.live()
                        }),
                    );
                    AssertHelper::op_assign(t_911.live(), a_910);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_ARRAY_ITERATOR_PROTOTYPE_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__229 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_913, Message);
                    rt::temp!(t_916, basic_string<i8>);
                    rt::temp!(t_915, AssertHelper);
                    Message::ctor(t_913.p());
                    let a_914 = t_913.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_915.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_916.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_ARRAY_ITERATOR_PROTOTYPE_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_916.live()
                        }),
                    );
                    AssertHelper::op_assign(t_915.live(), a_914);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_ITERATOR_PROTOTYPE_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__230 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_917, Message);
                    rt::temp!(t_920, basic_string<i8>);
                    rt::temp!(t_919, AssertHelper);
                    Message::ctor(t_917.p());
                    let a_918 = t_917.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_919.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_920.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_ITERATOR_PROTOTYPE_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_920.live()
                        }),
                    );
                    AssertHelper::op_assign(t_919.live(), a_918);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_MAP_ITERATOR_PROTOTYPE_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__231 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_921, Message);
                    rt::temp!(t_924, basic_string<i8>);
                    rt::temp!(t_923, AssertHelper);
                    Message::ctor(t_921.p());
                    let a_922 = t_921.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_923.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_924.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_MAP_ITERATOR_PROTOTYPE_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_924.live()
                        }),
                    );
                    AssertHelper::op_assign(t_923.live(), a_922);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_OBJECT_PROTOTYPE_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__232 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_925, Message);
                    rt::temp!(t_928, basic_string<i8>);
                    rt::temp!(t_927, AssertHelper);
                    Message::ctor(t_925.p());
                    let a_926 = t_925.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_927.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_928.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_OBJECT_PROTOTYPE_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_928.live()
                        }),
                    );
                    AssertHelper::op_assign(t_927.live(), a_926);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_PROMISE_PROTOTYPE_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__233 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_929, Message);
                    rt::temp!(t_932, basic_string<i8>);
                    rt::temp!(t_931, AssertHelper);
                    Message::ctor(t_929.p());
                    let a_930 = t_929.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_931.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_932.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_PROMISE_PROTOTYPE_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_932.live()
                        }),
                    );
                    AssertHelper::op_assign(t_931.live(), a_930);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_REG_EXP_PROTOTYPE_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__234 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_933, Message);
                    rt::temp!(t_936, basic_string<i8>);
                    rt::temp!(t_935, AssertHelper);
                    Message::ctor(t_933.p());
                    let a_934 = t_933.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_935.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_936.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_REG_EXP_PROTOTYPE_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_936.live()
                        }),
                    );
                    AssertHelper::op_assign(t_935.live(), a_934);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_SET_ITERATOR_PROTOTYPE_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__235 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_937, Message);
                    rt::temp!(t_940, basic_string<i8>);
                    rt::temp!(t_939, AssertHelper);
                    Message::ctor(t_937.p());
                    let a_938 = t_937.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_939.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_940.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_SET_ITERATOR_PROTOTYPE_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_940.live()
                        }),
                    );
                    AssertHelper::op_assign(t_939.live(), a_938);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_SET_PROTOTYPE_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__236 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_941, Message);
                    rt::temp!(t_944, basic_string<i8>);
                    rt::temp!(t_943, AssertHelper);
                    Message::ctor(t_941.p());
                    let a_942 = t_941.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_943.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_944.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_SET_PROTOTYPE_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_944.live()
                        }),
                    );
                    AssertHelper::op_assign(t_943.live(), a_942);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_STRING_ITERATOR_PROTOTYPE_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__237 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_945, Message);
                    rt::temp!(t_948, basic_string<i8>);
                    rt::temp!(t_947, AssertHelper);
                    Message::ctor(t_945.p());
                    let a_946 = t_945.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_947.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_948.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_STRING_ITERATOR_PROTOTYPE_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_948.live()
                        }),
                    );
                    AssertHelper::op_assign(t_947.live(), a_946);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_TYPED_ARRAY_PROTOTYPE_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__238 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_949, Message);
                    rt::temp!(t_952, basic_string<i8>);
                    rt::temp!(t_951, AssertHelper);
                    Message::ctor(t_949.p());
                    let a_950 = t_949.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_951.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_952.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_TYPED_ARRAY_PROTOTYPE_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_952.live()
                        }),
                    );
                    AssertHelper::op_assign(t_951.live(), a_950);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_ITERATOR_CONCAT_HELPER_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__239 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_953, Message);
                    rt::temp!(t_956, basic_string<i8>);
                    rt::temp!(t_955, AssertHelper);
                    Message::ctor(t_953.p());
                    let a_954 = t_953.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_955.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_956.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_ITERATOR_CONCAT_HELPER_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_956.live()
                        }),
                    );
                    AssertHelper::op_assign(t_955.live(), a_954);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_ITERATOR_DROP_HELPER_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__240 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_957, Message);
                    rt::temp!(t_960, basic_string<i8>);
                    rt::temp!(t_959, AssertHelper);
                    Message::ctor(t_957.p());
                    let a_958 = t_957.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_959.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_960.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_ITERATOR_DROP_HELPER_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_960.live()
                        }),
                    );
                    AssertHelper::op_assign(t_959.live(), a_958);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_ITERATOR_FILTER_HELPER_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__241 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_961, Message);
                    rt::temp!(t_964, basic_string<i8>);
                    rt::temp!(t_963, AssertHelper);
                    Message::ctor(t_961.p());
                    let a_962 = t_961.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_963.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_964.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_ITERATOR_FILTER_HELPER_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_964.live()
                        }),
                    );
                    AssertHelper::op_assign(t_963.live(), a_962);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_ITERATOR_FLAT_MAP_HELPER_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__242 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_965, Message);
                    rt::temp!(t_968, basic_string<i8>);
                    rt::temp!(t_967, AssertHelper);
                    Message::ctor(t_965.p());
                    let a_966 = t_965.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_967.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_968.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_ITERATOR_FLAT_MAP_HELPER_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_968.live()
                        }),
                    );
                    AssertHelper::op_assign(t_967.live(), a_966);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_ITERATOR_MAP_HELPER_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__243 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_969, Message);
                    rt::temp!(t_972, basic_string<i8>);
                    rt::temp!(t_971, AssertHelper);
                    Message::ctor(t_969.p());
                    let a_970 = t_969.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_971.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_972.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_ITERATOR_MAP_HELPER_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_972.live()
                        }),
                    );
                    AssertHelper::op_assign(t_971.live(), a_970);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_ITERATOR_TAKE_HELPER_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__244 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_973, Message);
                    rt::temp!(t_976, basic_string<i8>);
                    rt::temp!(t_975, AssertHelper);
                    Message::ctor(t_973.p());
                    let a_974 = t_973.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_975.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_976.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_ITERATOR_TAKE_HELPER_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_976.live()
                        }),
                    );
                    AssertHelper::op_assign(t_975.live(), a_974);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_ITERATOR_ZIP_HELPER_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__245 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_977, Message);
                    rt::temp!(t_980, basic_string<i8>);
                    rt::temp!(t_979, AssertHelper);
                    Message::ctor(t_977.p());
                    let a_978 = t_977.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_979.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_980.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_ITERATOR_ZIP_HELPER_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_980.live()
                        }),
                    );
                    AssertHelper::op_assign(t_979.live(), a_978);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_ITERATOR_ZIP_KEYED_HELPER_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__246 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_981, Message);
                    rt::temp!(t_984, basic_string<i8>);
                    rt::temp!(t_983, AssertHelper);
                    Message::ctor(t_981.p());
                    let a_982 = t_981.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_983.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_984.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_ITERATOR_ZIP_KEYED_HELPER_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_984.live()
                        }),
                    );
                    AssertHelper::op_assign(t_983.live(), a_982);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_MAP_KEY_ITERATOR_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__247 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_985, Message);
                    rt::temp!(t_988, basic_string<i8>);
                    rt::temp!(t_987, AssertHelper);
                    Message::ctor(t_985.p());
                    let a_986 = t_985.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_987.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_988.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_MAP_KEY_ITERATOR_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_988.live()
                        }),
                    );
                    AssertHelper::op_assign(t_987.live(), a_986);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_MAP_KEY_VALUE_ITERATOR_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__248 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_989, Message);
                    rt::temp!(t_992, basic_string<i8>);
                    rt::temp!(t_991, AssertHelper);
                    Message::ctor(t_989.p());
                    let a_990 = t_989.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_991.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_992.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_MAP_KEY_VALUE_ITERATOR_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_992.live()
                        }),
                    );
                    AssertHelper::op_assign(t_991.live(), a_990);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_MAP_VALUE_ITERATOR_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__249 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_993, Message);
                    rt::temp!(t_996, basic_string<i8>);
                    rt::temp!(t_995, AssertHelper);
                    Message::ctor(t_993.p());
                    let a_994 = t_993.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_995.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_996.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_MAP_VALUE_ITERATOR_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_996.live()
                        }),
                    );
                    AssertHelper::op_assign(t_995.live(), a_994);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_SET_KEY_VALUE_ITERATOR_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__250 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_997, Message);
                    rt::temp!(t_1000, basic_string<i8>);
                    rt::temp!(t_999, AssertHelper);
                    Message::ctor(t_997.p());
                    let a_998 = t_997.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_999.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_1000.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_SET_KEY_VALUE_ITERATOR_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_1000.live()
                        }),
                    );
                    AssertHelper::op_assign(t_999.live(), a_998);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_SET_VALUE_ITERATOR_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__251 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1001, Message);
                    rt::temp!(t_1004, basic_string<i8>);
                    rt::temp!(t_1003, AssertHelper);
                    Message::ctor(t_1001.p());
                    let a_1002 = t_1001.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_1003.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_1004.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_SET_VALUE_ITERATOR_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_1004.live()
                        }),
                    );
                    AssertHelper::op_assign(t_1003.live(), a_1002);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_DISPOSABLE_STACK_BASE_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__252 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1005, Message);
                    rt::temp!(t_1008, basic_string<i8>);
                    rt::temp!(t_1007, AssertHelper);
                    Message::ctor(t_1005.p());
                    let a_1006 = t_1005.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_1007.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_1008.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_DISPOSABLE_STACK_BASE_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_1008.live()
                        }),
                    );
                    AssertHelper::op_assign(t_1007.live(), a_1006);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_ASYNC_DISPOSABLE_STACK_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__253 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1009, Message);
                    rt::temp!(t_1012, basic_string<i8>);
                    rt::temp!(t_1011, AssertHelper);
                    Message::ctor(t_1009.p());
                    let a_1010 = t_1009.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_1011.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_1012.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_ASYNC_DISPOSABLE_STACK_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_1012.live()
                        }),
                    );
                    AssertHelper::op_assign(t_1011.live(), a_1010);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_SYNC_DISPOSABLE_STACK_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__254 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1013, Message);
                    rt::temp!(t_1016, basic_string<i8>);
                    rt::temp!(t_1015, AssertHelper);
                    Message::ctor(t_1013.p());
                    let a_1014 = t_1013.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_1015.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_1016.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_SYNC_DISPOSABLE_STACK_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_1016.live()
                        }),
                    );
                    AssertHelper::op_assign(t_1015.live(), a_1014);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_GENERATOR_OBJECT_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__255 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1017, Message);
                    rt::temp!(t_1020, basic_string<i8>);
                    rt::temp!(t_1019, AssertHelper);
                    Message::ctor(t_1017.p());
                    let a_1018 = t_1017.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_1019.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_1020.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_GENERATOR_OBJECT_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_1020.live()
                        }),
                    );
                    AssertHelper::op_assign(t_1019.live(), a_1018);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_ASYNC_FUNCTION_OBJECT_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__256 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1021, Message);
                    rt::temp!(t_1024, basic_string<i8>);
                    rt::temp!(t_1023, AssertHelper);
                    Message::ctor(t_1021.p());
                    let a_1022 = t_1021.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_1023.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_1024.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_ASYNC_FUNCTION_OBJECT_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_1024.live()
                        }),
                    );
                    AssertHelper::op_assign(t_1023.live(), a_1022);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_ASYNC_GENERATOR_OBJECT_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__257 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1025, Message);
                    rt::temp!(t_1028, basic_string<i8>);
                    rt::temp!(t_1027, AssertHelper);
                    Message::ctor(t_1025.p());
                    let a_1026 = t_1025.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_1027.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_1028.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_ASYNC_GENERATOR_OBJECT_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_1028.live()
                        }),
                    );
                    AssertHelper::op_assign(t_1027.live(), a_1026);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_MAP_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__258 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1029, Message);
                    rt::temp!(t_1032, basic_string<i8>);
                    rt::temp!(t_1031, AssertHelper);
                    Message::ctor(t_1029.p());
                    let a_1030 = t_1029.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_1031.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_1032.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_MAP_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_1032.live()
                        }),
                    );
                    AssertHelper::op_assign(t_1031.live(), a_1030);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_SET_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__259 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1033, Message);
                    rt::temp!(t_1036, basic_string<i8>);
                    rt::temp!(t_1035, AssertHelper);
                    Message::ctor(t_1033.p());
                    let a_1034 = t_1033.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_1035.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_1036.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_SET_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_1036.live()
                        }),
                    );
                    AssertHelper::op_assign(t_1035.live(), a_1034);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_OBJECT_WITH_EMBEDDER_SLOTS_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__260 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1037, Message);
                    rt::temp!(t_1040, basic_string<i8>);
                    rt::temp!(t_1039, AssertHelper);
                    Message::ctor(t_1037.p());
                    let a_1038 = t_1037.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_1039.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_1040.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_OBJECT_WITH_EMBEDDER_SLOTS_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_1040.live()
                        }),
                    );
                    AssertHelper::op_assign(t_1039.live(), a_1038);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_PROMISE_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__261 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1041, Message);
                    rt::temp!(t_1044, basic_string<i8>);
                    rt::temp!(t_1043, AssertHelper);
                    Message::ctor(t_1041.p());
                    let a_1042 = t_1041.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_1043.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_1044.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_PROMISE_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_1044.live()
                        }),
                    );
                    AssertHelper::op_assign(t_1043.live(), a_1042);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_WEAK_MAP_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__262 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1045, Message);
                    rt::temp!(t_1048, basic_string<i8>);
                    rt::temp!(t_1047, AssertHelper);
                    Message::ctor(t_1045.p());
                    let a_1046 = t_1045.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_1047.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_1048.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_WEAK_MAP_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_1048.live()
                        }),
                    );
                    AssertHelper::op_assign(t_1047.live(), a_1046);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_WEAK_SET_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__263 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1049, Message);
                    rt::temp!(t_1052, basic_string<i8>);
                    rt::temp!(t_1051, AssertHelper);
                    Message::ctor(t_1049.p());
                    let a_1050 = t_1049.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_1051.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_1052.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_WEAK_SET_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_1052.live()
                        }),
                    );
                    AssertHelper::op_assign(t_1051.live(), a_1050);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_ARGUMENTS_OBJECT_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__264 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1053, Message);
                    rt::temp!(t_1056, basic_string<i8>);
                    rt::temp!(t_1055, AssertHelper);
                    Message::ctor(t_1053.p());
                    let a_1054 = t_1053.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_1055.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_1056.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_ARGUMENTS_OBJECT_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_1056.live()
                        }),
                    );
                    AssertHelper::op_assign(t_1055.live(), a_1054);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_ARRAY_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__265 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1057, Message);
                    rt::temp!(t_1060, basic_string<i8>);
                    rt::temp!(t_1059, AssertHelper);
                    Message::ctor(t_1057.p());
                    let a_1058 = t_1057.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_1059.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_1060.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_ARRAY_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_1060.live()
                        }),
                    );
                    AssertHelper::op_assign(t_1059.live(), a_1058);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_ARRAY_ITERATOR_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__266 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1061, Message);
                    rt::temp!(t_1064, basic_string<i8>);
                    rt::temp!(t_1063, AssertHelper);
                    Message::ctor(t_1061.p());
                    let a_1062 = t_1061.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_1063.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_1064.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_ARRAY_ITERATOR_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_1064.live()
                        }),
                    );
                    AssertHelper::op_assign(t_1063.live(), a_1062);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_ASYNC_FROM_SYNC_ITERATOR_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__267 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1065, Message);
                    rt::temp!(t_1068, basic_string<i8>);
                    rt::temp!(t_1067, AssertHelper);
                    Message::ctor(t_1065.p());
                    let a_1066 = t_1065.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_1067.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_1068.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_ASYNC_FROM_SYNC_ITERATOR_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_1068.live()
                        }),
                    );
                    AssertHelper::op_assign(t_1067.live(), a_1066);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_COLLATOR_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__268 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1069, Message);
                    rt::temp!(t_1072, basic_string<i8>);
                    rt::temp!(t_1071, AssertHelper);
                    Message::ctor(t_1069.p());
                    let a_1070 = t_1069.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_1071.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_1072.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_COLLATOR_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_1072.live()
                        }),
                    );
                    AssertHelper::op_assign(t_1071.live(), a_1070);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_CONTEXT_EXTENSION_OBJECT_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__269 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1073, Message);
                    rt::temp!(t_1076, basic_string<i8>);
                    rt::temp!(t_1075, AssertHelper);
                    Message::ctor(t_1073.p());
                    let a_1074 = t_1073.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_1075.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_1076.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_CONTEXT_EXTENSION_OBJECT_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_1076.live()
                        }),
                    );
                    AssertHelper::op_assign(t_1075.live(), a_1074);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_DATE_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__270 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1077, Message);
                    rt::temp!(t_1080, basic_string<i8>);
                    rt::temp!(t_1079, AssertHelper);
                    Message::ctor(t_1077.p());
                    let a_1078 = t_1077.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_1079.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_1080.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_DATE_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_1080.live()
                        }),
                    );
                    AssertHelper::op_assign(t_1079.live(), a_1078);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_DATE_TIME_FORMAT_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__271 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1081, Message);
                    rt::temp!(t_1084, basic_string<i8>);
                    rt::temp!(t_1083, AssertHelper);
                    Message::ctor(t_1081.p());
                    let a_1082 = t_1081.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_1083.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_1084.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_DATE_TIME_FORMAT_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_1084.live()
                        }),
                    );
                    AssertHelper::op_assign(t_1083.live(), a_1082);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_DISPLAY_NAMES_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__272 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1085, Message);
                    rt::temp!(t_1088, basic_string<i8>);
                    rt::temp!(t_1087, AssertHelper);
                    Message::ctor(t_1085.p());
                    let a_1086 = t_1085.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_1087.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_1088.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_DISPLAY_NAMES_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_1088.live()
                        }),
                    );
                    AssertHelper::op_assign(t_1087.live(), a_1086);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_DURATION_FORMAT_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__273 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1089, Message);
                    rt::temp!(t_1092, basic_string<i8>);
                    rt::temp!(t_1091, AssertHelper);
                    Message::ctor(t_1089.p());
                    let a_1090 = t_1089.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_1091.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_1092.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_DURATION_FORMAT_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_1092.live()
                        }),
                    );
                    AssertHelper::op_assign(t_1091.live(), a_1090);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_ERROR_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__274 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1093, Message);
                    rt::temp!(t_1096, basic_string<i8>);
                    rt::temp!(t_1095, AssertHelper);
                    Message::ctor(t_1093.p());
                    let a_1094 = t_1093.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_1095.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_1096.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_ERROR_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_1096.live()
                        }),
                    );
                    AssertHelper::op_assign(t_1095.live(), a_1094);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_EXTERNAL_OBJECT_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__275 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1097, Message);
                    rt::temp!(t_1100, basic_string<i8>);
                    rt::temp!(t_1099, AssertHelper);
                    Message::ctor(t_1097.p());
                    let a_1098 = t_1097.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_1099.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_1100.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_EXTERNAL_OBJECT_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_1100.live()
                        }),
                    );
                    AssertHelper::op_assign(t_1099.live(), a_1098);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_FINALIZATION_REGISTRY_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__276 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1101, Message);
                    rt::temp!(t_1104, basic_string<i8>);
                    rt::temp!(t_1103, AssertHelper);
                    Message::ctor(t_1101.p());
                    let a_1102 = t_1101.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_1103.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_1104.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_FINALIZATION_REGISTRY_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_1104.live()
                        }),
                    );
                    AssertHelper::op_assign(t_1103.live(), a_1102);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_LIST_FORMAT_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__277 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1105, Message);
                    rt::temp!(t_1108, basic_string<i8>);
                    rt::temp!(t_1107, AssertHelper);
                    Message::ctor(t_1105.p());
                    let a_1106 = t_1105.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_1107.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_1108.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_LIST_FORMAT_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_1108.live()
                        }),
                    );
                    AssertHelper::op_assign(t_1107.live(), a_1106);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_LOCALE_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__278 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1109, Message);
                    rt::temp!(t_1112, basic_string<i8>);
                    rt::temp!(t_1111, AssertHelper);
                    Message::ctor(t_1109.p());
                    let a_1110 = t_1109.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_1111.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_1112.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_LOCALE_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_1112.live()
                        }),
                    );
                    AssertHelper::op_assign(t_1111.live(), a_1110);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_MESSAGE_OBJECT_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__279 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1113, Message);
                    rt::temp!(t_1116, basic_string<i8>);
                    rt::temp!(t_1115, AssertHelper);
                    Message::ctor(t_1113.p());
                    let a_1114 = t_1113.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_1115.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_1116.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_MESSAGE_OBJECT_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_1116.live()
                        }),
                    );
                    AssertHelper::op_assign(t_1115.live(), a_1114);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_NUMBER_FORMAT_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__280 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1117, Message);
                    rt::temp!(t_1120, basic_string<i8>);
                    rt::temp!(t_1119, AssertHelper);
                    Message::ctor(t_1117.p());
                    let a_1118 = t_1117.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_1119.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_1120.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_NUMBER_FORMAT_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_1120.live()
                        }),
                    );
                    AssertHelper::op_assign(t_1119.live(), a_1118);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_PLURAL_RULES_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__281 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1121, Message);
                    rt::temp!(t_1124, basic_string<i8>);
                    rt::temp!(t_1123, AssertHelper);
                    Message::ctor(t_1121.p());
                    let a_1122 = t_1121.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_1123.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_1124.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_PLURAL_RULES_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_1124.live()
                        }),
                    );
                    AssertHelper::op_assign(t_1123.live(), a_1122);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_RAW_JSON_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__282 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1125, Message);
                    rt::temp!(t_1128, basic_string<i8>);
                    rt::temp!(t_1127, AssertHelper);
                    Message::ctor(t_1125.p());
                    let a_1126 = t_1125.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_1127.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_1128.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_RAW_JSON_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_1128.live()
                        }),
                    );
                    AssertHelper::op_assign(t_1127.live(), a_1126);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_REG_EXP_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__283 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1129, Message);
                    rt::temp!(t_1132, basic_string<i8>);
                    rt::temp!(t_1131, AssertHelper);
                    Message::ctor(t_1129.p());
                    let a_1130 = t_1129.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_1131.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_1132.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_REG_EXP_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_1132.live()
                        }),
                    );
                    AssertHelper::op_assign(t_1131.live(), a_1130);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_REG_EXP_STRING_ITERATOR_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__284 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1133, Message);
                    rt::temp!(t_1136, basic_string<i8>);
                    rt::temp!(t_1135, AssertHelper);
                    Message::ctor(t_1133.p());
                    let a_1134 = t_1133.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_1135.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_1136.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_REG_EXP_STRING_ITERATOR_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_1136.live()
                        }),
                    );
                    AssertHelper::op_assign(t_1135.live(), a_1134);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_RELATIVE_TIME_FORMAT_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__285 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1137, Message);
                    rt::temp!(t_1140, basic_string<i8>);
                    rt::temp!(t_1139, AssertHelper);
                    Message::ctor(t_1137.p());
                    let a_1138 = t_1137.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_1139.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_1140.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_RELATIVE_TIME_FORMAT_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_1140.live()
                        }),
                    );
                    AssertHelper::op_assign(t_1139.live(), a_1138);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_SEGMENT_ITERATOR_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__286 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1141, Message);
                    rt::temp!(t_1144, basic_string<i8>);
                    rt::temp!(t_1143, AssertHelper);
                    Message::ctor(t_1141.p());
                    let a_1142 = t_1141.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_1143.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_1144.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_SEGMENT_ITERATOR_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_1144.live()
                        }),
                    );
                    AssertHelper::op_assign(t_1143.live(), a_1142);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_SEGMENTER_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__287 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1145, Message);
                    rt::temp!(t_1148, basic_string<i8>);
                    rt::temp!(t_1147, AssertHelper);
                    Message::ctor(t_1145.p());
                    let a_1146 = t_1145.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_1147.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_1148.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_SEGMENTER_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_1148.live()
                        }),
                    );
                    AssertHelper::op_assign(t_1147.live(), a_1146);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_SEGMENTS_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__288 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1149, Message);
                    rt::temp!(t_1152, basic_string<i8>);
                    rt::temp!(t_1151, AssertHelper);
                    Message::ctor(t_1149.p());
                    let a_1150 = t_1149.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_1151.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_1152.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_SEGMENTS_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_1152.live()
                        }),
                    );
                    AssertHelper::op_assign(t_1151.live(), a_1150);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_SHADOW_REALM_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__289 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1153, Message);
                    rt::temp!(t_1156, basic_string<i8>);
                    rt::temp!(t_1155, AssertHelper);
                    Message::ctor(t_1153.p());
                    let a_1154 = t_1153.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_1155.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_1156.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_SHADOW_REALM_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_1156.live()
                        }),
                    );
                    AssertHelper::op_assign(t_1155.live(), a_1154);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_STRING_ITERATOR_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__290 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1157, Message);
                    rt::temp!(t_1160, basic_string<i8>);
                    rt::temp!(t_1159, AssertHelper);
                    Message::ctor(t_1157.p());
                    let a_1158 = t_1157.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_1159.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_1160.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_STRING_ITERATOR_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_1160.live()
                        }),
                    );
                    AssertHelper::op_assign(t_1159.live(), a_1158);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_TEMPORAL_DURATION_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__291 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1161, Message);
                    rt::temp!(t_1164, basic_string<i8>);
                    rt::temp!(t_1163, AssertHelper);
                    Message::ctor(t_1161.p());
                    let a_1162 = t_1161.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_1163.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_1164.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_TEMPORAL_DURATION_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_1164.live()
                        }),
                    );
                    AssertHelper::op_assign(t_1163.live(), a_1162);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_TEMPORAL_INSTANT_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__292 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1165, Message);
                    rt::temp!(t_1168, basic_string<i8>);
                    rt::temp!(t_1167, AssertHelper);
                    Message::ctor(t_1165.p());
                    let a_1166 = t_1165.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_1167.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_1168.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_TEMPORAL_INSTANT_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_1168.live()
                        }),
                    );
                    AssertHelper::op_assign(t_1167.live(), a_1166);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_TEMPORAL_PLAIN_DATE_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__293 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1169, Message);
                    rt::temp!(t_1172, basic_string<i8>);
                    rt::temp!(t_1171, AssertHelper);
                    Message::ctor(t_1169.p());
                    let a_1170 = t_1169.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_1171.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_1172.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_TEMPORAL_PLAIN_DATE_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_1172.live()
                        }),
                    );
                    AssertHelper::op_assign(t_1171.live(), a_1170);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_TEMPORAL_PLAIN_DATE_TIME_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__294 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1173, Message);
                    rt::temp!(t_1176, basic_string<i8>);
                    rt::temp!(t_1175, AssertHelper);
                    Message::ctor(t_1173.p());
                    let a_1174 = t_1173.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_1175.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_1176.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_TEMPORAL_PLAIN_DATE_TIME_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_1176.live()
                        }),
                    );
                    AssertHelper::op_assign(t_1175.live(), a_1174);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_TEMPORAL_PLAIN_MONTH_DAY_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__295 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1177, Message);
                    rt::temp!(t_1180, basic_string<i8>);
                    rt::temp!(t_1179, AssertHelper);
                    Message::ctor(t_1177.p());
                    let a_1178 = t_1177.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_1179.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_1180.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_TEMPORAL_PLAIN_MONTH_DAY_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_1180.live()
                        }),
                    );
                    AssertHelper::op_assign(t_1179.live(), a_1178);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_TEMPORAL_PLAIN_TIME_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__296 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1181, Message);
                    rt::temp!(t_1184, basic_string<i8>);
                    rt::temp!(t_1183, AssertHelper);
                    Message::ctor(t_1181.p());
                    let a_1182 = t_1181.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_1183.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_1184.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_TEMPORAL_PLAIN_TIME_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_1184.live()
                        }),
                    );
                    AssertHelper::op_assign(t_1183.live(), a_1182);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_TEMPORAL_PLAIN_YEAR_MONTH_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__297 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1185, Message);
                    rt::temp!(t_1188, basic_string<i8>);
                    rt::temp!(t_1187, AssertHelper);
                    Message::ctor(t_1185.p());
                    let a_1186 = t_1185.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_1187.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_1188.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_TEMPORAL_PLAIN_YEAR_MONTH_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_1188.live()
                        }),
                    );
                    AssertHelper::op_assign(t_1187.live(), a_1186);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_TEMPORAL_ZONED_DATE_TIME_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__298 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1189, Message);
                    rt::temp!(t_1192, basic_string<i8>);
                    rt::temp!(t_1191, AssertHelper);
                    Message::ctor(t_1189.p());
                    let a_1190 = t_1189.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_1191.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_1192.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_TEMPORAL_ZONED_DATE_TIME_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_1192.live()
                        }),
                    );
                    AssertHelper::op_assign(t_1191.live(), a_1190);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_V8_BREAK_ITERATOR_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__299 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1193, Message);
                    rt::temp!(t_1196, basic_string<i8>);
                    rt::temp!(t_1195, AssertHelper);
                    Message::ctor(t_1193.p());
                    let a_1194 = t_1193.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_1195.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_1196.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_V8_BREAK_ITERATOR_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_1196.live()
                        }),
                    );
                    AssertHelper::op_assign(t_1195.live(), a_1194);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_VALID_ITERATOR_WRAPPER_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__300 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1197, Message);
                    rt::temp!(t_1200, basic_string<i8>);
                    rt::temp!(t_1199, AssertHelper);
                    Message::ctor(t_1197.p());
                    let a_1198 = t_1197.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_1199.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_1200.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_VALID_ITERATOR_WRAPPER_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_1200.live()
                        }),
                    );
                    AssertHelper::op_assign(t_1199.live(), a_1198);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"JS_WEAK_REF_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__301 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1201, Message);
                    rt::temp!(t_1204, basic_string<i8>);
                    rt::temp!(t_1203, AssertHelper);
                    Message::ctor(t_1201.p());
                    let a_1202 = t_1201.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_1203.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_1204.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"JS_WEAK_REF_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_1204.live()
                        }),
                    );
                    AssertHelper::op_assign(t_1203.live(), a_1202);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"WASM_CUSTOM_MAP_WRAPPER_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__302 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1205, Message);
                    rt::temp!(t_1208, basic_string<i8>);
                    rt::temp!(t_1207, AssertHelper);
                    Message::ctor(t_1205.p());
                    let a_1206 = t_1205.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_1207.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_1208.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"WASM_CUSTOM_MAP_WRAPPER_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_1208.live()
                        }),
                    );
                    AssertHelper::op_assign(t_1207.live(), a_1206);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"WASM_EXCEPTION_PACKAGE_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__303 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1209, Message);
                    rt::temp!(t_1212, basic_string<i8>);
                    rt::temp!(t_1211, AssertHelper);
                    Message::ctor(t_1209.p());
                    let a_1210 = t_1209.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_1211.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_1212.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"WASM_EXCEPTION_PACKAGE_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_1212.live()
                        }),
                    );
                    AssertHelper::op_assign(t_1211.live(), a_1210);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"WASM_GLOBAL_OBJECT_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__304 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1213, Message);
                    rt::temp!(t_1216, basic_string<i8>);
                    rt::temp!(t_1215, AssertHelper);
                    Message::ctor(t_1213.p());
                    let a_1214 = t_1213.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_1215.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_1216.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"WASM_GLOBAL_OBJECT_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_1216.live()
                        }),
                    );
                    AssertHelper::op_assign(t_1215.live(), a_1214);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"WASM_INSTANCE_OBJECT_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__305 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1217, Message);
                    rt::temp!(t_1220, basic_string<i8>);
                    rt::temp!(t_1219, AssertHelper);
                    Message::ctor(t_1217.p());
                    let a_1218 = t_1217.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_1219.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_1220.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"WASM_INSTANCE_OBJECT_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_1220.live()
                        }),
                    );
                    AssertHelper::op_assign(t_1219.live(), a_1218);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"WASM_MEMORY_OBJECT_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__306 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1221, Message);
                    rt::temp!(t_1224, basic_string<i8>);
                    rt::temp!(t_1223, AssertHelper);
                    Message::ctor(t_1221.p());
                    let a_1222 = t_1221.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_1223.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_1224.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"WASM_MEMORY_OBJECT_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_1224.live()
                        }),
                    );
                    AssertHelper::op_assign(t_1223.live(), a_1222);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"WASM_MODULE_OBJECT_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__307 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1225, Message);
                    rt::temp!(t_1228, basic_string<i8>);
                    rt::temp!(t_1227, AssertHelper);
                    Message::ctor(t_1225.p());
                    let a_1226 = t_1225.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_1227.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_1228.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"WASM_MODULE_OBJECT_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_1228.live()
                        }),
                    );
                    AssertHelper::op_assign(t_1227.live(), a_1226);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"WASM_SUSPENDING_OBJECT_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__308 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1229, Message);
                    rt::temp!(t_1232, basic_string<i8>);
                    rt::temp!(t_1231, AssertHelper);
                    Message::ctor(t_1229.p());
                    let a_1230 = t_1229.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_1231.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_1232.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"WASM_SUSPENDING_OBJECT_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_1232.live()
                        }),
                    );
                    AssertHelper::op_assign(t_1231.live(), a_1230);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"WASM_TABLE_OBJECT_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__309 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1233, Message);
                    rt::temp!(t_1236, basic_string<i8>);
                    rt::temp!(t_1235, AssertHelper);
                    Message::ctor(t_1233.p());
                    let a_1234 = t_1233.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_1235.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_1236.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"WASM_TABLE_OBJECT_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_1236.live()
                        }),
                    );
                    AssertHelper::op_assign(t_1235.live(), a_1234);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"WASM_TAG_OBJECT_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__310 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1237, Message);
                    rt::temp!(t_1240, basic_string<i8>);
                    rt::temp!(t_1239, AssertHelper);
                    Message::ctor(t_1237.p());
                    let a_1238 = t_1237.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_1239.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_1240.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"WASM_TAG_OBJECT_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_1240.live()
                        }),
                    );
                    AssertHelper::op_assign(t_1239.live(), a_1238);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains_const_i8_ptr(
                    &raw const virtual_types,
                    c"WASM_VALUE_OBJECT_TYPE".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__311 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1241, Message);
                    rt::temp!(t_1244, basic_string<i8>);
                    rt::temp!(t_1243, AssertHelper);
                    Message::ctor(t_1241.p());
                    let a_1242 = t_1241.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_1243.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_1244.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Contains(virtual_types, \"WASM_VALUE_OBJECT_TYPE\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_1244.live()
                        }),
                    );
                    AssertHelper::op_assign(t_1243.live(), a_1242);
                }
            }
        }
    }
}

pub static ObjectStats_NoClashWithInstanceTypes_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ObjectStats_NoClashWithInstanceTypes_Test_test_info_() {
    *ObjectStats_NoClashWithInstanceTypes_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_e075);
            <basic_string<i8>>::ctor_0(t_1.p(), c"ObjectStats".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"NoClashWithInstanceTypes".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        25,
                    );
                    t_2.live()
                },
                GetTestTypeId(),
                SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                    25,
                ),
                SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/heap/object-stats-unittest.cc".as_ptr(),
                    25,
                ),
                unique_ptr_e075::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<ObjectStats_NoClashWithInstanceTypes_Test>>(
                        TestFactoryImpl::<ObjectStats_NoClashWithInstanceTypes_Test>::internal_new_bfba1(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl ObjectStats_NoClashWithInstanceTypes_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}
