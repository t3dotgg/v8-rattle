// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/torque/ls-server-data-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_4d4d_24d4d, make_unique_T_712, unique_ptr_0ae2, unique_ptr_0bba, unique_ptr_2432, unique_ptr_2c42,
    unique_ptr_2d5e, unique_ptr_52ea, unique_ptr_6143, unique_ptr_8993, unique_ptr_f2ae,
};
use crate::lib::__optional::optional::{
    __Cr_optional_15d95, __Cr_optional_695cf, __optional_move_base_SourceFileMap_0,
    __optional_storage_base_SourcePosition,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::vector_Declarable_ptr;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::base::contextual::{ContextualVariable, ContextualVariable_Scope};
use crate::src::torque::server_data::LanguageServerData;
use crate::src::torque::source_positions::{LineAndColumn, SourceFileMap, SourceId, SourcePosition};
use crate::src::torque::torque_compiler::{CompileTorque, TorqueCompilerOptions, TorqueCompilerResult};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestCompiler {
    pub file_map_scope: ContextualVariable_Scope<SourceFileMap, SourceFileMap>,
    pub server_data_scope: ContextualVariable_Scope<LanguageServerData, LanguageServerData>,
}

impl rt::Destroy for TestCompiler {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestCompiler) { TestCompiler::dtor(this) }
}

impl TestCompiler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ContextualVariable_Scope::<SourceFileMap, SourceFileMap>::ctor_i8_array_ref(
            &raw mut (*this).file_map_scope,
            rt::EMPTY.as_ptr() as *const [i8; 1],
        );
        ContextualVariable_Scope::<LanguageServerData, LanguageServerData>::base_ctor_39_f6370(
            &raw mut (*this).server_data_scope,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ContextualVariable_Scope::<LanguageServerData, LanguageServerData>::base_dtor_d45c8(
            &raw mut (*this).server_data_scope,
        );
        ContextualVariable_Scope::<SourceFileMap, SourceFileMap>::base_dtor_c490f(&raw mut (*this).file_map_scope);
    }

    #[inline]
    pub unsafe fn Compile(this: *mut Self, source: *const basic_string<i8>) {
        rt::local!(options, TorqueCompilerOptions);
        TorqueCompilerOptions::ctor(options);
        let _options = rt::guard(options);
        <basic_string<i8>>::op_assign_i8_ptr(&raw mut (*options).output_directory, rt::EMPTY.as_ptr());
        (*options).collect_language_server_data = true;
        (*options).force_assert_statements = true;
        rt::local!(result, TorqueCompilerResult);
        {
            rt::temp!(t_1, TorqueCompilerOptions);
            TorqueCompilerOptions::ctor_TorqueCompilerOptions_ref(t_1.p(), options);
            CompileTorque(result, source, t_1.live());
        }
        let _result = rt::guard(result);
        SourceFileMap::op_assign(
            ContextualVariable::<SourceFileMap, SourceFileMap>::base_Get_644c8(),
            __Cr_optional_695cf::<SourceFileMap, __optional_move_base_SourceFileMap_0>::__Cr_op_deref_6c06b(
                &raw mut (*result).source_file_map,
            ),
        );
        LanguageServerData::op_assign(
            ContextualVariable::<LanguageServerData, LanguageServerData>::base_Get_189dd(),
            &raw mut (*result).language_server_data,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServer_GotoTypeDefinition_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServer_GotoTypeDefinition_Test_vtable {
    pub destroy: unsafe fn(*mut LanguageServer_GotoTypeDefinition_Test),
    pub delete: unsafe fn(*mut LanguageServer_GotoTypeDefinition_Test),
    pub SetUp: unsafe fn(*mut LanguageServer_GotoTypeDefinition_Test),
    pub TearDown: unsafe fn(*mut LanguageServer_GotoTypeDefinition_Test),
    pub TestBody: unsafe fn(*mut LanguageServer_GotoTypeDefinition_Test),
    pub Setup: unsafe fn(*mut LanguageServer_GotoTypeDefinition_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LanguageServer_GotoTypeDefinition_Test_VTABLE: rt::Const<(
    rt::VTable<LanguageServer_GotoTypeDefinition_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LanguageServer_GotoTypeDefinition_Test_vtable {
        destroy: LanguageServer_GotoTypeDefinition_Test::dtor,
        delete: |p0| unsafe {
            LanguageServer_GotoTypeDefinition_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LanguageServer_GotoTypeDefinition_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LanguageServer_GotoTypeDefinition_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const LanguageServer_GotoTypeDefinition_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(source, basic_string<i8>);
        <basic_string<i8>>::ctor_0(source, c"type void;\ntype never;\ntype T1 generates 'TNode<Object>';\ntype T2 generates 'TNode<Object>';\nmacro SomeMacro(a: T1, b: T2): T1 { return a; }".as_ptr(), rt::zeroed!(allocator<i8>));
        let _source = rt::guard(source);
        rt::local!(compiler, TestCompiler);
        TestCompiler::ctor(compiler);
        let _compiler = rt::guard(compiler);
        TestCompiler::Compile(compiler, source);
        // Find the definition for type 'T1' of argument 'a' on line 4.
        let id: SourceId = {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"dummy-filename.tq".as_ptr(), rt::zeroed!(allocator<i8>));
            SourceFileMap::GetSourceId(t_1.live())
        };
        let mut maybe_position = LanguageServerData::FindDefinition(id, LineAndColumn::WithUnknownOffset(4, 19));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    __optional_storage_base_SourcePosition::__Cr_has_value_const_8f61d(
                        &raw const maybe_position.base.base.base.base.base,
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_4.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/torque/ls-server-data-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        48,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_5.p(),
                                &raw const gtest_are_.assertion_result,
                                c"maybe_position.has_value()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_5.live()
                        }),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_SourcePosition_SourcePosition(
                &raw mut gtest_ar,
                c"*maybe_position".as_ptr(),
                c"(SourcePosition{id, LineAndColumn::WithUnknownOffset(2, 5), LineAndColumn::WithUnknownOffset(2, 7)})"
                    .as_ptr(),
                __Cr_optional_15d95::<SourcePosition>::__Cr_op_deref_c7901(&raw mut maybe_position),
                &SourcePosition {
                    source: id,
                    start: LineAndColumn::WithUnknownOffset(2, 5),
                    end: LineAndColumn::WithUnknownOffset(2, 7),
                },
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_6, Message);
                    rt::temp!(t_8, AssertHelper);
                    Message::ctor(t_6.p());
                    let a_7 = t_6.live() as *const Message;
                    AssertHelper::ctor(
                        t_8.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/torque/ls-server-data-unittest.cc".as_ptr(),
                        51,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
            }
        }
        // Find the defintion for type 'T2' of argument 'b' on line 4.
        maybe_position = LanguageServerData::FindDefinition(id, LineAndColumn::WithUnknownOffset(4, 26));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    __optional_storage_base_SourcePosition::__Cr_has_value_const_8f61d(
                        &raw const maybe_position.base.base.base.base.base,
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, basic_string<i8>);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/torque/ls-server-data-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        56,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"maybe_position.has_value()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_SourcePosition_SourcePosition(
                &raw mut gtest_ar,
                c"*maybe_position".as_ptr(),
                c"(SourcePosition{id, LineAndColumn::WithUnknownOffset(3, 5), LineAndColumn::WithUnknownOffset(3, 7)})"
                    .as_ptr(),
                __Cr_optional_15d95::<SourcePosition>::__Cr_op_deref_c7901(&raw mut maybe_position),
                &SourcePosition {
                    source: id,
                    start: LineAndColumn::WithUnknownOffset(3, 5),
                    end: LineAndColumn::WithUnknownOffset(3, 7),
                },
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/torque/ls-server-data-unittest.cc".as_ptr(),
                        59,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
    }
}

pub static LanguageServer_GotoTypeDefinition_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LanguageServer_GotoTypeDefinition_Test_test_info_() {
    *LanguageServer_GotoTypeDefinition_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_2c42);
            <basic_string<i8>>::ctor_0(t_1.p(), c"LanguageServer".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"GotoTypeDefinition".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/torque/ls-server-data-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        33,
                    );
                    t_2.live()
                },
                GetTestTypeId(),
                SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/torque/ls-server-data-unittest.cc".as_ptr(),
                    33,
                ),
                SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/torque/ls-server-data-unittest.cc".as_ptr(),
                    33,
                ),
                unique_ptr_2c42::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<LanguageServer_GotoTypeDefinition_Test>>(
                        TestFactoryImpl::<LanguageServer_GotoTypeDefinition_Test>::internal_new_965e4(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl LanguageServer_GotoTypeDefinition_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServer_GotoTypeDefinitionExtends_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServer_GotoTypeDefinitionExtends_Test_vtable {
    pub destroy: unsafe fn(*mut LanguageServer_GotoTypeDefinitionExtends_Test),
    pub delete: unsafe fn(*mut LanguageServer_GotoTypeDefinitionExtends_Test),
    pub SetUp: unsafe fn(*mut LanguageServer_GotoTypeDefinitionExtends_Test),
    pub TearDown: unsafe fn(*mut LanguageServer_GotoTypeDefinitionExtends_Test),
    pub TestBody: unsafe fn(*mut LanguageServer_GotoTypeDefinitionExtends_Test),
    pub Setup: unsafe fn(*mut LanguageServer_GotoTypeDefinitionExtends_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LanguageServer_GotoTypeDefinitionExtends_Test_VTABLE: rt::Const<(
    rt::VTable<LanguageServer_GotoTypeDefinitionExtends_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LanguageServer_GotoTypeDefinitionExtends_Test_vtable {
        destroy: LanguageServer_GotoTypeDefinitionExtends_Test::dtor,
        delete: |p0| unsafe {
            LanguageServer_GotoTypeDefinitionExtends_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LanguageServer_GotoTypeDefinitionExtends_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LanguageServer_GotoTypeDefinitionExtends_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const LanguageServer_GotoTypeDefinitionExtends_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(source, basic_string<i8>);
        <basic_string<i8>>::ctor_0(
            source,
            c"type void;\ntype never;\ntype T1 generates 'TNode<T1>';\ntype T2 extends T1 generates 'TNode<T2>';"
                .as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        let _source = rt::guard(source);
        rt::local!(compiler, TestCompiler);
        TestCompiler::ctor(compiler);
        let _compiler = rt::guard(compiler);
        TestCompiler::Compile(compiler, source);
        // Find the definition for 'T1' of the extends clause on line 3.
        let id: SourceId = {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"dummy-filename.tq".as_ptr(), rt::zeroed!(allocator<i8>));
            SourceFileMap::GetSourceId(t_1.live())
        };
        let mut maybe_position = LanguageServerData::FindDefinition(id, LineAndColumn::WithUnknownOffset(3, 16));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    __optional_storage_base_SourcePosition::__Cr_has_value_const_8f61d(
                        &raw const maybe_position.base.base.base.base.base,
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_4.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/torque/ls-server-data-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        76,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_5.p(),
                                &raw const gtest_are_.assertion_result,
                                c"maybe_position.has_value()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_5.live()
                        }),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_SourcePosition_SourcePosition(
                &raw mut gtest_ar,
                c"*maybe_position".as_ptr(),
                c"(SourcePosition{id, LineAndColumn::WithUnknownOffset(2, 5), LineAndColumn::WithUnknownOffset(2, 7)})"
                    .as_ptr(),
                __Cr_optional_15d95::<SourcePosition>::__Cr_op_deref_c7901(&raw mut maybe_position),
                &SourcePosition {
                    source: id,
                    start: LineAndColumn::WithUnknownOffset(2, 5),
                    end: LineAndColumn::WithUnknownOffset(2, 7),
                },
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_6, Message);
                    rt::temp!(t_8, AssertHelper);
                    Message::ctor(t_6.p());
                    let a_7 = t_6.live() as *const Message;
                    AssertHelper::ctor(
                        t_8.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/torque/ls-server-data-unittest.cc".as_ptr(),
                        79,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
            }
        }
    }
}

pub static LanguageServer_GotoTypeDefinitionExtends_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LanguageServer_GotoTypeDefinitionExtends_Test_test_info_() {
    *LanguageServer_GotoTypeDefinitionExtends_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2d5e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LanguageServer".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GotoTypeDefinitionExtends".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/ls-server-data-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    62,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/ls-server-data-unittest.cc".as_ptr(),
                62,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/ls-server-data-unittest.cc".as_ptr(),
                62,
            ),
            unique_ptr_2d5e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LanguageServer_GotoTypeDefinitionExtends_Test>>(
                    TestFactoryImpl::<LanguageServer_GotoTypeDefinitionExtends_Test>::internal_new_4cfab(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LanguageServer_GotoTypeDefinitionExtends_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServer_GotoTypeDefinitionNoDataForFile_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServer_GotoTypeDefinitionNoDataForFile_Test_vtable {
    pub destroy: unsafe fn(*mut LanguageServer_GotoTypeDefinitionNoDataForFile_Test),
    pub delete: unsafe fn(*mut LanguageServer_GotoTypeDefinitionNoDataForFile_Test),
    pub SetUp: unsafe fn(*mut LanguageServer_GotoTypeDefinitionNoDataForFile_Test),
    pub TearDown: unsafe fn(*mut LanguageServer_GotoTypeDefinitionNoDataForFile_Test),
    pub TestBody: unsafe fn(*mut LanguageServer_GotoTypeDefinitionNoDataForFile_Test),
    pub Setup:
        unsafe fn(*mut LanguageServer_GotoTypeDefinitionNoDataForFile_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LanguageServer_GotoTypeDefinitionNoDataForFile_Test_VTABLE: rt::Const<(
    rt::VTable<LanguageServer_GotoTypeDefinitionNoDataForFile_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LanguageServer_GotoTypeDefinitionNoDataForFile_Test_vtable {
        destroy: LanguageServer_GotoTypeDefinitionNoDataForFile_Test::dtor,
        delete: |p0| unsafe {
            LanguageServer_GotoTypeDefinitionNoDataForFile_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LanguageServer_GotoTypeDefinitionNoDataForFile_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LanguageServer_GotoTypeDefinitionNoDataForFile_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const LanguageServer_GotoTypeDefinitionNoDataForFile_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(server_data_scope, ContextualVariable_Scope<LanguageServerData, LanguageServerData>);
        ContextualVariable_Scope::<LanguageServerData, LanguageServerData>::base_ctor_39_f6370(server_data_scope);
        let _server_data_scope = rt::guard(server_data_scope);
        rt::local!(file_scope, ContextualVariable_Scope<SourceFileMap, SourceFileMap>);
        ContextualVariable_Scope::<SourceFileMap, SourceFileMap>::ctor_i8_array_ref(
            file_scope,
            rt::EMPTY.as_ptr() as *const [i8; 1],
        );
        let _file_scope = rt::guard(file_scope);
        let test_id: SourceId = {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"test.tq".as_ptr(), rt::zeroed!(allocator<i8>));
            SourceFileMap::AddSource(t_1.live())
        };
        // Regression test, this step should not crash.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_optional_SourcePosition_0(
                    &mut LanguageServerData::FindDefinition(test_id, LineAndColumn::WithUnknownOffset(0, 0)),
                ),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/torque/ls-server-data-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        89,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_5.p(),
                                &raw const gtest_are_.assertion_result,
                                c"LanguageServerData::FindDefinition( test_id, LineAndColumn::WithUnknownOffset(0, 0))"
                                    .as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_5.live()
                        }),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
        }
    }
}

pub static LanguageServer_GotoTypeDefinitionNoDataForFile_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LanguageServer_GotoTypeDefinitionNoDataForFile_Test_test_info_() {
    *LanguageServer_GotoTypeDefinitionNoDataForFile_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2432);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LanguageServer".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GotoTypeDefinitionNoDataForFile".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/ls-server-data-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    82,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/ls-server-data-unittest.cc".as_ptr(),
                82,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/ls-server-data-unittest.cc".as_ptr(),
                82,
            ),
            unique_ptr_2432::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LanguageServer_GotoTypeDefinitionNoDataForFile_Test>>(
                    TestFactoryImpl::<LanguageServer_GotoTypeDefinitionNoDataForFile_Test>::internal_new_5435b(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LanguageServer_GotoTypeDefinitionNoDataForFile_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

// TODO(almuthanna): This test was skipped because it causes a crash when it is
// ran on Fuchsia. This issue should be solved later on
// Ticket: https://crbug.com/1028617

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServer_GotoLabelDefinitionInSignature_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServer_GotoLabelDefinitionInSignature_Test_vtable {
    pub destroy: unsafe fn(*mut LanguageServer_GotoLabelDefinitionInSignature_Test),
    pub delete: unsafe fn(*mut LanguageServer_GotoLabelDefinitionInSignature_Test),
    pub SetUp: unsafe fn(*mut LanguageServer_GotoLabelDefinitionInSignature_Test),
    pub TearDown: unsafe fn(*mut LanguageServer_GotoLabelDefinitionInSignature_Test),
    pub TestBody: unsafe fn(*mut LanguageServer_GotoLabelDefinitionInSignature_Test),
    pub Setup:
        unsafe fn(*mut LanguageServer_GotoLabelDefinitionInSignature_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LanguageServer_GotoLabelDefinitionInSignature_Test_VTABLE: rt::Const<(
    rt::VTable<LanguageServer_GotoLabelDefinitionInSignature_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LanguageServer_GotoLabelDefinitionInSignature_Test_vtable {
        destroy: LanguageServer_GotoLabelDefinitionInSignature_Test::dtor,
        delete: |p0| unsafe {
            LanguageServer_GotoLabelDefinitionInSignature_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LanguageServer_GotoLabelDefinitionInSignature_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LanguageServer_GotoLabelDefinitionInSignature_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const LanguageServer_GotoLabelDefinitionInSignature_Test_VTABLE.0.0.slots as *const rt::Table;
        // TODO(almuthanna): This test was skipped because it causes a crash when it is
        // ran on Fuchsia. This issue should be solved later on
        // Ticket: https://crbug.com/1028617
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(source, basic_string<i8>);
        <basic_string<i8>>::ctor_0(source, c"type void;\ntype never;\nmacro Foo(): never labels Fail {\n  goto Fail;\n}\nmacro Bar(): void labels Bailout {\n  Foo() otherwise Bailout;\n}\n".as_ptr(), rt::zeroed!(allocator<i8>));
        let _source = rt::guard(source);
        rt::local!(compiler, TestCompiler);
        TestCompiler::ctor(compiler);
        let _compiler = rt::guard(compiler);
        TestCompiler::Compile(compiler, source);
        // Find the definition for 'Bailout' of the otherwise clause on line 6.
        let id: SourceId = {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"dummy-filename.tq".as_ptr(), rt::zeroed!(allocator<i8>));
            SourceFileMap::GetSourceId(t_1.live())
        };
        let mut maybe_position = LanguageServerData::FindDefinition(id, LineAndColumn::WithUnknownOffset(6, 18));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    __optional_storage_base_SourcePosition::__Cr_has_value_const_8f61d(
                        &raw const maybe_position.base.base.base.base.base,
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_4.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/torque/ls-server-data-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        114,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_5.p(),
                                &raw const gtest_are_.assertion_result,
                                c"maybe_position.has_value()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_5.live()
                        }),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_SourcePosition_SourcePosition(&raw mut gtest_ar, c"*maybe_position".as_ptr(), c"(SourcePosition{id, LineAndColumn::WithUnknownOffset(5, 25), LineAndColumn::WithUnknownOffset(5, 32)})".as_ptr(), __Cr_optional_15d95::<SourcePosition>::__Cr_op_deref_c7901(&raw mut maybe_position), &SourcePosition { source: id, start: LineAndColumn::WithUnknownOffset(5, 25), end: LineAndColumn::WithUnknownOffset(5, 32) });
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_6, Message);
                    rt::temp!(t_8, AssertHelper);
                    Message::ctor(t_6.p());
                    let a_7 = t_6.live() as *const Message;
                    AssertHelper::ctor(
                        t_8.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/torque/ls-server-data-unittest.cc".as_ptr(),
                        117,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
            }
        }
    }
}

pub static LanguageServer_GotoLabelDefinitionInSignature_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LanguageServer_GotoLabelDefinitionInSignature_Test_test_info_() {
    *LanguageServer_GotoLabelDefinitionInSignature_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6143);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LanguageServer".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GotoLabelDefinitionInSignature".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/ls-server-data-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    96,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/ls-server-data-unittest.cc".as_ptr(),
                96,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/ls-server-data-unittest.cc".as_ptr(),
                96,
            ),
            unique_ptr_6143::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LanguageServer_GotoLabelDefinitionInSignature_Test>>(
                    TestFactoryImpl::<LanguageServer_GotoLabelDefinitionInSignature_Test>::internal_new_03ece(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LanguageServer_GotoLabelDefinitionInSignature_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServer_GotoLabelDefinitionInTryBlock_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServer_GotoLabelDefinitionInTryBlock_Test_vtable {
    pub destroy: unsafe fn(*mut LanguageServer_GotoLabelDefinitionInTryBlock_Test),
    pub delete: unsafe fn(*mut LanguageServer_GotoLabelDefinitionInTryBlock_Test),
    pub SetUp: unsafe fn(*mut LanguageServer_GotoLabelDefinitionInTryBlock_Test),
    pub TearDown: unsafe fn(*mut LanguageServer_GotoLabelDefinitionInTryBlock_Test),
    pub TestBody: unsafe fn(*mut LanguageServer_GotoLabelDefinitionInTryBlock_Test),
    pub Setup:
        unsafe fn(*mut LanguageServer_GotoLabelDefinitionInTryBlock_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LanguageServer_GotoLabelDefinitionInTryBlock_Test_VTABLE: rt::Const<(
    rt::VTable<LanguageServer_GotoLabelDefinitionInTryBlock_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LanguageServer_GotoLabelDefinitionInTryBlock_Test_vtable {
        destroy: LanguageServer_GotoLabelDefinitionInTryBlock_Test::dtor,
        delete: |p0| unsafe {
            LanguageServer_GotoLabelDefinitionInTryBlock_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LanguageServer_GotoLabelDefinitionInTryBlock_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LanguageServer_GotoLabelDefinitionInTryBlock_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const LanguageServer_GotoLabelDefinitionInTryBlock_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(source, basic_string<i8>);
        <basic_string<i8>>::ctor_0(source, c"type void;\ntype never;\nmacro Foo(): never labels Fail {\n  goto Fail;\n}\nmacro Bar(): void {\n  try { Foo() otherwise Bailout; }\n  label Bailout {}\n}\n".as_ptr(), rt::zeroed!(allocator<i8>));
        let _source = rt::guard(source);
        rt::local!(compiler, TestCompiler);
        TestCompiler::ctor(compiler);
        let _compiler = rt::guard(compiler);
        TestCompiler::Compile(compiler, source);
        // Find the definition for 'Bailout' of the otherwise clause on line 6.
        let id: SourceId = {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"dummy-filename.tq".as_ptr(), rt::zeroed!(allocator<i8>));
            SourceFileMap::GetSourceId(t_1.live())
        };
        let mut maybe_position = LanguageServerData::FindDefinition(id, LineAndColumn::WithUnknownOffset(6, 25));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    __optional_storage_base_SourcePosition::__Cr_has_value_const_8f61d(
                        &raw const maybe_position.base.base.base.base.base,
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_4.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/torque/ls-server-data-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        140,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_5.p(),
                                &raw const gtest_are_.assertion_result,
                                c"maybe_position.has_value()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_5.live()
                        }),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_SourcePosition_SourcePosition(&raw mut gtest_ar, c"*maybe_position".as_ptr(), c"(SourcePosition{id, LineAndColumn::WithUnknownOffset(7, 8), LineAndColumn::WithUnknownOffset(7, 15)})".as_ptr(), __Cr_optional_15d95::<SourcePosition>::__Cr_op_deref_c7901(&raw mut maybe_position), &SourcePosition { source: id, start: LineAndColumn::WithUnknownOffset(7, 8), end: LineAndColumn::WithUnknownOffset(7, 15) });
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_6, Message);
                    rt::temp!(t_8, AssertHelper);
                    Message::ctor(t_6.p());
                    let a_7 = t_6.live() as *const Message;
                    AssertHelper::ctor(
                        t_8.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/torque/ls-server-data-unittest.cc".as_ptr(),
                        143,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
            }
        }
    }
}

pub static LanguageServer_GotoLabelDefinitionInTryBlock_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LanguageServer_GotoLabelDefinitionInTryBlock_Test_test_info_() {
    *LanguageServer_GotoLabelDefinitionInTryBlock_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f2ae);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LanguageServer".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GotoLabelDefinitionInTryBlock".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/ls-server-data-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    121,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/ls-server-data-unittest.cc".as_ptr(),
                121,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/ls-server-data-unittest.cc".as_ptr(),
                121,
            ),
            unique_ptr_f2ae::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LanguageServer_GotoLabelDefinitionInTryBlock_Test>>(
                    TestFactoryImpl::<LanguageServer_GotoLabelDefinitionInTryBlock_Test>::internal_new_132da(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LanguageServer_GotoLabelDefinitionInTryBlock_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

// TODO(almuthanna): This test was skipped because it causes a crash when it is
// ran on Fuchsia. This issue should be solved later on
// Ticket: https://crbug.com/1028617

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServer_GotoDefinitionClassSuperType_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServer_GotoDefinitionClassSuperType_Test_vtable {
    pub destroy: unsafe fn(*mut LanguageServer_GotoDefinitionClassSuperType_Test),
    pub delete: unsafe fn(*mut LanguageServer_GotoDefinitionClassSuperType_Test),
    pub SetUp: unsafe fn(*mut LanguageServer_GotoDefinitionClassSuperType_Test),
    pub TearDown: unsafe fn(*mut LanguageServer_GotoDefinitionClassSuperType_Test),
    pub TestBody: unsafe fn(*mut LanguageServer_GotoDefinitionClassSuperType_Test),
    pub Setup:
        unsafe fn(*mut LanguageServer_GotoDefinitionClassSuperType_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LanguageServer_GotoDefinitionClassSuperType_Test_VTABLE: rt::Const<(
    rt::VTable<LanguageServer_GotoDefinitionClassSuperType_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LanguageServer_GotoDefinitionClassSuperType_Test_vtable {
        destroy: LanguageServer_GotoDefinitionClassSuperType_Test::dtor,
        delete: |p0| unsafe {
            LanguageServer_GotoDefinitionClassSuperType_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LanguageServer_GotoDefinitionClassSuperType_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LanguageServer_GotoDefinitionClassSuperType_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const LanguageServer_GotoDefinitionClassSuperType_Test_VTABLE.0.0.slots as *const rt::Table;
        // TODO(almuthanna): This test was skipped because it causes a crash when it is
        // ran on Fuchsia. This issue should be solved later on
        // Ticket: https://crbug.com/1028617
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(source, basic_string<i8>);
        <basic_string<i8>>::ctor_0(source, c"type void;\ntype never;\ntype Tagged generates 'TNode<Object>' constexpr 'ObjectPtr';\nextern class HeapObject extends Tagged {}".as_ptr(), rt::zeroed!(allocator<i8>));
        let _source = rt::guard(source);
        rt::local!(compiler, TestCompiler);
        TestCompiler::ctor(compiler);
        let _compiler = rt::guard(compiler);
        TestCompiler::Compile(compiler, source);
        // Find the definition for 'Tagged' of the 'extends' on line 3.
        let id: SourceId = {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"dummy-filename.tq".as_ptr(), rt::zeroed!(allocator<i8>));
            SourceFileMap::GetSourceId(t_1.live())
        };
        let mut maybe_position = LanguageServerData::FindDefinition(id, LineAndColumn::WithUnknownOffset(3, 33));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    __optional_storage_base_SourcePosition::__Cr_has_value_const_8f61d(
                        &raw const maybe_position.base.base.base.base.base,
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_4.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/torque/ls-server-data-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        164,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_5.p(),
                                &raw const gtest_are_.assertion_result,
                                c"maybe_position.has_value()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_5.live()
                        }),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_SourcePosition_SourcePosition(&raw mut gtest_ar, c"*maybe_position".as_ptr(), c"(SourcePosition{id, LineAndColumn::WithUnknownOffset(2, 5), LineAndColumn::WithUnknownOffset(2, 11)})".as_ptr(), __Cr_optional_15d95::<SourcePosition>::__Cr_op_deref_c7901(&raw mut maybe_position), &SourcePosition { source: id, start: LineAndColumn::WithUnknownOffset(2, 5), end: LineAndColumn::WithUnknownOffset(2, 11) });
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_6, Message);
                    rt::temp!(t_8, AssertHelper);
                    Message::ctor(t_6.p());
                    let a_7 = t_6.live() as *const Message;
                    AssertHelper::ctor(
                        t_8.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/torque/ls-server-data-unittest.cc".as_ptr(),
                        167,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
            }
        }
    }
}

pub static LanguageServer_GotoDefinitionClassSuperType_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LanguageServer_GotoDefinitionClassSuperType_Test_test_info_() {
    *LanguageServer_GotoDefinitionClassSuperType_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0bba);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LanguageServer".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GotoDefinitionClassSuperType".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/ls-server-data-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    150,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/ls-server-data-unittest.cc".as_ptr(),
                150,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/ls-server-data-unittest.cc".as_ptr(),
                150,
            ),
            unique_ptr_0bba::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LanguageServer_GotoDefinitionClassSuperType_Test>>(
                    TestFactoryImpl::<LanguageServer_GotoDefinitionClassSuperType_Test>::internal_new_84ba9(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LanguageServer_GotoDefinitionClassSuperType_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServer_GotoLabelDefinitionInSignatureGotoStmt_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServer_GotoLabelDefinitionInSignatureGotoStmt_Test_vtable {
    pub destroy: unsafe fn(*mut LanguageServer_GotoLabelDefinitionInSignatureGotoStmt_Test),
    pub delete: unsafe fn(*mut LanguageServer_GotoLabelDefinitionInSignatureGotoStmt_Test),
    pub SetUp: unsafe fn(*mut LanguageServer_GotoLabelDefinitionInSignatureGotoStmt_Test),
    pub TearDown: unsafe fn(*mut LanguageServer_GotoLabelDefinitionInSignatureGotoStmt_Test),
    pub TestBody: unsafe fn(*mut LanguageServer_GotoLabelDefinitionInSignatureGotoStmt_Test),
    pub Setup: unsafe fn(
        *mut LanguageServer_GotoLabelDefinitionInSignatureGotoStmt_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LanguageServer_GotoLabelDefinitionInSignatureGotoStmt_Test_VTABLE: rt::Const<(
    rt::VTable<LanguageServer_GotoLabelDefinitionInSignatureGotoStmt_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LanguageServer_GotoLabelDefinitionInSignatureGotoStmt_Test_vtable {
        destroy: LanguageServer_GotoLabelDefinitionInSignatureGotoStmt_Test::dtor,
        delete: |p0| unsafe {
            LanguageServer_GotoLabelDefinitionInSignatureGotoStmt_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LanguageServer_GotoLabelDefinitionInSignatureGotoStmt_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LanguageServer_GotoLabelDefinitionInSignatureGotoStmt_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const LanguageServer_GotoLabelDefinitionInSignatureGotoStmt_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(source, basic_string<i8>);
        <basic_string<i8>>::ctor_0(
            source,
            c"type void;\ntype never;\nmacro Foo(): never labels Fail {\n  goto Fail;\n}\n".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        let _source = rt::guard(source);
        rt::local!(compiler, TestCompiler);
        TestCompiler::ctor(compiler);
        let _compiler = rt::guard(compiler);
        TestCompiler::Compile(compiler, source);
        // Find the definition for 'Fail' of the goto statement on line 3.
        let id: SourceId = {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"dummy-filename.tq".as_ptr(), rt::zeroed!(allocator<i8>));
            SourceFileMap::GetSourceId(t_1.live())
        };
        let mut maybe_position = LanguageServerData::FindDefinition(id, LineAndColumn::WithUnknownOffset(3, 7));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    __optional_storage_base_SourcePosition::__Cr_has_value_const_8f61d(
                        &raw const maybe_position.base.base.base.base.base,
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_4.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/torque/ls-server-data-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        186,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_5.p(),
                                &raw const gtest_are_.assertion_result,
                                c"maybe_position.has_value()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_5.live()
                        }),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_SourcePosition_SourcePosition(&raw mut gtest_ar, c"*maybe_position".as_ptr(), c"(SourcePosition{id, LineAndColumn::WithUnknownOffset(2, 26), LineAndColumn::WithUnknownOffset(2, 30)})".as_ptr(), __Cr_optional_15d95::<SourcePosition>::__Cr_op_deref_c7901(&raw mut maybe_position), &SourcePosition { source: id, start: LineAndColumn::WithUnknownOffset(2, 26), end: LineAndColumn::WithUnknownOffset(2, 30) });
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_6, Message);
                    rt::temp!(t_8, AssertHelper);
                    Message::ctor(t_6.p());
                    let a_7 = t_6.live() as *const Message;
                    AssertHelper::ctor(
                        t_8.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/torque/ls-server-data-unittest.cc".as_ptr(),
                        189,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
            }
        }
    }
}

pub static LanguageServer_GotoLabelDefinitionInSignatureGotoStmt_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_LanguageServer_GotoLabelDefinitionInSignatureGotoStmt_Test_test_info_() {
    *LanguageServer_GotoLabelDefinitionInSignatureGotoStmt_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_4d4d_24d4d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LanguageServer".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GotoLabelDefinitionInSignatureGotoStmt".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/ls-server-data-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    171,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/ls-server-data-unittest.cc".as_ptr(),
                171,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/ls-server-data-unittest.cc".as_ptr(),
                171,
            ),
            __Cr_unique_ptr_4d4d_24d4d::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<LanguageServer_GotoLabelDefinitionInSignatureGotoStmt_Test>,
                >(TestFactoryImpl::<
                    LanguageServer_GotoLabelDefinitionInSignatureGotoStmt_Test,
                >::internal_new_44787());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LanguageServer_GotoLabelDefinitionInSignatureGotoStmt_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServer_GotoLabelDefinitionInTryBlockGoto_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServer_GotoLabelDefinitionInTryBlockGoto_Test_vtable {
    pub destroy: unsafe fn(*mut LanguageServer_GotoLabelDefinitionInTryBlockGoto_Test),
    pub delete: unsafe fn(*mut LanguageServer_GotoLabelDefinitionInTryBlockGoto_Test),
    pub SetUp: unsafe fn(*mut LanguageServer_GotoLabelDefinitionInTryBlockGoto_Test),
    pub TearDown: unsafe fn(*mut LanguageServer_GotoLabelDefinitionInTryBlockGoto_Test),
    pub TestBody: unsafe fn(*mut LanguageServer_GotoLabelDefinitionInTryBlockGoto_Test),
    pub Setup: unsafe fn(
        *mut LanguageServer_GotoLabelDefinitionInTryBlockGoto_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LanguageServer_GotoLabelDefinitionInTryBlockGoto_Test_VTABLE: rt::Const<(
    rt::VTable<LanguageServer_GotoLabelDefinitionInTryBlockGoto_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LanguageServer_GotoLabelDefinitionInTryBlockGoto_Test_vtable {
        destroy: LanguageServer_GotoLabelDefinitionInTryBlockGoto_Test::dtor,
        delete: |p0| unsafe {
            LanguageServer_GotoLabelDefinitionInTryBlockGoto_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LanguageServer_GotoLabelDefinitionInTryBlockGoto_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LanguageServer_GotoLabelDefinitionInTryBlockGoto_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const LanguageServer_GotoLabelDefinitionInTryBlockGoto_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(source, basic_string<i8>);
        <basic_string<i8>>::ctor_0(
            source,
            c"type void;\ntype never;\nmacro Bar(): void {\n  try { goto Bailout; }\n  label Bailout {}\n}\n".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        let _source = rt::guard(source);
        rt::local!(compiler, TestCompiler);
        TestCompiler::ctor(compiler);
        let _compiler = rt::guard(compiler);
        TestCompiler::Compile(compiler, source);
        // Find the definition for 'Bailout' of the goto statement on line 3.
        let id: SourceId = {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"dummy-filename.tq".as_ptr(), rt::zeroed!(allocator<i8>));
            SourceFileMap::GetSourceId(t_1.live())
        };
        let mut maybe_position = LanguageServerData::FindDefinition(id, LineAndColumn::WithUnknownOffset(3, 13));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    __optional_storage_base_SourcePosition::__Cr_has_value_const_8f61d(
                        &raw const maybe_position.base.base.base.base.base,
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_4.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/torque/ls-server-data-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        208,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_5.p(),
                                &raw const gtest_are_.assertion_result,
                                c"maybe_position.has_value()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_5.live()
                        }),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_SourcePosition_SourcePosition(&raw mut gtest_ar, c"*maybe_position".as_ptr(), c"(SourcePosition{id, LineAndColumn::WithUnknownOffset(4, 8), LineAndColumn::WithUnknownOffset(4, 15)})".as_ptr(), __Cr_optional_15d95::<SourcePosition>::__Cr_op_deref_c7901(&raw mut maybe_position), &SourcePosition { source: id, start: LineAndColumn::WithUnknownOffset(4, 8), end: LineAndColumn::WithUnknownOffset(4, 15) });
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_6, Message);
                    rt::temp!(t_8, AssertHelper);
                    Message::ctor(t_6.p());
                    let a_7 = t_6.live() as *const Message;
                    AssertHelper::ctor(
                        t_8.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/torque/ls-server-data-unittest.cc".as_ptr(),
                        211,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
            }
        }
    }
}

pub static LanguageServer_GotoLabelDefinitionInTryBlockGoto_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_LanguageServer_GotoLabelDefinitionInTryBlockGoto_Test_test_info_() {
    *LanguageServer_GotoLabelDefinitionInTryBlockGoto_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_52ea);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LanguageServer".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GotoLabelDefinitionInTryBlockGoto".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/ls-server-data-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    192,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/ls-server-data-unittest.cc".as_ptr(),
                192,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/ls-server-data-unittest.cc".as_ptr(),
                192,
            ),
            unique_ptr_52ea::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LanguageServer_GotoLabelDefinitionInTryBlockGoto_Test>>(
                    TestFactoryImpl::<LanguageServer_GotoLabelDefinitionInTryBlockGoto_Test>::internal_new_3becd(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LanguageServer_GotoLabelDefinitionInTryBlockGoto_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServer_GotoLabelDefinitionGotoInOtherwise_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServer_GotoLabelDefinitionGotoInOtherwise_Test_vtable {
    pub destroy: unsafe fn(*mut LanguageServer_GotoLabelDefinitionGotoInOtherwise_Test),
    pub delete: unsafe fn(*mut LanguageServer_GotoLabelDefinitionGotoInOtherwise_Test),
    pub SetUp: unsafe fn(*mut LanguageServer_GotoLabelDefinitionGotoInOtherwise_Test),
    pub TearDown: unsafe fn(*mut LanguageServer_GotoLabelDefinitionGotoInOtherwise_Test),
    pub TestBody: unsafe fn(*mut LanguageServer_GotoLabelDefinitionGotoInOtherwise_Test),
    pub Setup: unsafe fn(
        *mut LanguageServer_GotoLabelDefinitionGotoInOtherwise_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LanguageServer_GotoLabelDefinitionGotoInOtherwise_Test_VTABLE: rt::Const<(
    rt::VTable<LanguageServer_GotoLabelDefinitionGotoInOtherwise_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LanguageServer_GotoLabelDefinitionGotoInOtherwise_Test_vtable {
        destroy: LanguageServer_GotoLabelDefinitionGotoInOtherwise_Test::dtor,
        delete: |p0| unsafe {
            LanguageServer_GotoLabelDefinitionGotoInOtherwise_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LanguageServer_GotoLabelDefinitionGotoInOtherwise_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LanguageServer_GotoLabelDefinitionGotoInOtherwise_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const LanguageServer_GotoLabelDefinitionGotoInOtherwise_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(source, basic_string<i8>);
        <basic_string<i8>>::ctor_0(source, c"type void;\ntype never;\nmacro Foo(): never labels Fail {\n  goto Fail;\n}\nmacro Bar(): void {\n  try { Foo() otherwise goto Bailout; }\n  label Bailout {}\n}\n".as_ptr(), rt::zeroed!(allocator<i8>));
        let _source = rt::guard(source);
        rt::local!(compiler, TestCompiler);
        TestCompiler::ctor(compiler);
        let _compiler = rt::guard(compiler);
        TestCompiler::Compile(compiler, source);
        // Find the definition for 'Bailout' of the otherwise clause on line 6.
        let id: SourceId = {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"dummy-filename.tq".as_ptr(), rt::zeroed!(allocator<i8>));
            SourceFileMap::GetSourceId(t_1.live())
        };
        let mut maybe_position = LanguageServerData::FindDefinition(id, LineAndColumn::WithUnknownOffset(6, 30));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    __optional_storage_base_SourcePosition::__Cr_has_value_const_8f61d(
                        &raw const maybe_position.base.base.base.base.base,
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_4.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/torque/ls-server-data-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        233,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_5.p(),
                                &raw const gtest_are_.assertion_result,
                                c"maybe_position.has_value()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_5.live()
                        }),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_SourcePosition_SourcePosition(&raw mut gtest_ar, c"*maybe_position".as_ptr(), c"(SourcePosition{id, LineAndColumn::WithUnknownOffset(7, 8), LineAndColumn::WithUnknownOffset(7, 15)})".as_ptr(), __Cr_optional_15d95::<SourcePosition>::__Cr_op_deref_c7901(&raw mut maybe_position), &SourcePosition { source: id, start: LineAndColumn::WithUnknownOffset(7, 8), end: LineAndColumn::WithUnknownOffset(7, 15) });
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_6, Message);
                    rt::temp!(t_8, AssertHelper);
                    Message::ctor(t_6.p());
                    let a_7 = t_6.live() as *const Message;
                    AssertHelper::ctor(
                        t_8.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/torque/ls-server-data-unittest.cc".as_ptr(),
                        236,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
            }
        }
    }
}

pub static LanguageServer_GotoLabelDefinitionGotoInOtherwise_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_LanguageServer_GotoLabelDefinitionGotoInOtherwise_Test_test_info_() {
    *LanguageServer_GotoLabelDefinitionGotoInOtherwise_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0ae2);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LanguageServer".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GotoLabelDefinitionGotoInOtherwise".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/ls-server-data-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    214,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/ls-server-data-unittest.cc".as_ptr(),
                214,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/ls-server-data-unittest.cc".as_ptr(),
                214,
            ),
            unique_ptr_0ae2::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LanguageServer_GotoLabelDefinitionGotoInOtherwise_Test>>(
                    TestFactoryImpl::<LanguageServer_GotoLabelDefinitionGotoInOtherwise_Test>::internal_new_ae5c9(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LanguageServer_GotoLabelDefinitionGotoInOtherwise_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServer_SymbolsArePopulated_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServer_SymbolsArePopulated_Test_vtable {
    pub destroy: unsafe fn(*mut LanguageServer_SymbolsArePopulated_Test),
    pub delete: unsafe fn(*mut LanguageServer_SymbolsArePopulated_Test),
    pub SetUp: unsafe fn(*mut LanguageServer_SymbolsArePopulated_Test),
    pub TearDown: unsafe fn(*mut LanguageServer_SymbolsArePopulated_Test),
    pub TestBody: unsafe fn(*mut LanguageServer_SymbolsArePopulated_Test),
    pub Setup: unsafe fn(*mut LanguageServer_SymbolsArePopulated_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LanguageServer_SymbolsArePopulated_Test_VTABLE: rt::Const<(
    rt::VTable<LanguageServer_SymbolsArePopulated_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LanguageServer_SymbolsArePopulated_Test_vtable {
        destroy: LanguageServer_SymbolsArePopulated_Test::dtor,
        delete: |p0| unsafe {
            LanguageServer_SymbolsArePopulated_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LanguageServer_SymbolsArePopulated_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LanguageServer_SymbolsArePopulated_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const LanguageServer_SymbolsArePopulated_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Small test to ensure that the GlobalContext is correctly set in
        // the LanguageServerData class and declarables are sorted into the
        // SymbolsMap.
        rt::local!(source, basic_string<i8>);
        <basic_string<i8>>::ctor_0(source, c"\n      type void;\n      type never;\n\n      macro Foo(): never labels Fail {\n        goto Fail;\n      }\n  ".as_ptr(), rt::zeroed!(allocator<i8>));
        let _source = rt::guard(source);
        rt::local!(compiler, TestCompiler);
        TestCompiler::ctor(compiler);
        let _compiler = rt::guard(compiler);
        TestCompiler::Compile(compiler, source);
        let id: SourceId = {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"dummy-filename.tq".as_ptr(), rt::zeroed!(allocator<i8>));
            SourceFileMap::GetSourceId(t_1.live())
        };
        let symbols = LanguageServerData::SymbolsForSourceId(id);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(vector_Declarable_ptr::empty(symbols)),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_4.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/torque/ls-server-data-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        257,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_5.p(),
                                &raw const gtest_are_.assertion_result,
                                c"symbols.empty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_5.live()
                        }),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
                return;
            }
        }
    }
}

pub static LanguageServer_SymbolsArePopulated_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LanguageServer_SymbolsArePopulated_Test_test_info_() {
    *LanguageServer_SymbolsArePopulated_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_8993);
            <basic_string<i8>>::ctor_0(t_1.p(), c"LanguageServer".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"SymbolsArePopulated".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/torque/ls-server-data-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        239,
                    );
                    t_2.live()
                },
                GetTestTypeId(),
                SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/torque/ls-server-data-unittest.cc".as_ptr(),
                    239,
                ),
                SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/torque/ls-server-data-unittest.cc".as_ptr(),
                    239,
                ),
                unique_ptr_8993::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<LanguageServer_SymbolsArePopulated_Test>>(
                        TestFactoryImpl::<LanguageServer_SymbolsArePopulated_Test>::internal_new_d21ff(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl LanguageServer_SymbolsArePopulated_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}
