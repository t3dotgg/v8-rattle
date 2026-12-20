// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/torque/ls-server-data-unittest.cc

use crate::lib::memory::{
    UniquePtrLanguageServerGotoDefinitionClassSuperTypeTest,
    UniquePtrLanguageServerGotoLabelDefinitionGotoInOtherwiseTest,
    UniquePtrLanguageServerGotoLabelDefinitionInSignatureGotoStmtTest,
    UniquePtrLanguageServerGotoLabelDefinitionInSignatureTest,
    UniquePtrLanguageServerGotoLabelDefinitionInTryBlockGotoTest,
    UniquePtrLanguageServerGotoLabelDefinitionInTryBlockTest, UniquePtrLanguageServerGotoTypeDefinitionExtendsTest,
    UniquePtrLanguageServerGotoTypeDefinitionNoDataForFileTest, UniquePtrLanguageServerGotoTypeDefinitionTest,
    UniquePtrLanguageServerSymbolsArePopulatedTest, allocator, make_unique,
};
use crate::lib::optional::{OptionalMoveBaseSourceFileMap, OptionalStorageBaseSourcePosition, optional, optional_2};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::VectorDeclarablePtrAllocator;
use crate::src::base::contextual::{ContextualVariable, ContextualVariableScope};
use crate::src::torque::server_data::LanguageServerData;
use crate::src::torque::source_positions::{LineAndColumn, SourceFileMap, SourceId, SourcePosition};
use crate::src::torque::torque_compiler::{TorqueCompilerOptions, TorqueCompilerResult, compile_torque};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, get_test_type_id, make_and_register_test_info,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestCompiler {
    pub file_map_scope: ContextualVariableScope<SourceFileMap, SourceFileMap>,
    pub server_data_scope: ContextualVariableScope<LanguageServerData, LanguageServerData>,
}

impl TestCompiler {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ContextualVariableScope::<SourceFileMap, SourceFileMap>::construct_from_i8(
            &raw mut (*this).file_map_scope,
            rt::EMPTY.as_ptr() as *const [i8; 1],
        );
        ContextualVariableScope::<LanguageServerData, LanguageServerData>::construct_3(
            &raw mut (*this).server_data_scope,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ContextualVariableScope::<LanguageServerData, LanguageServerData>::destroy(&raw mut (*this).server_data_scope);
        ContextualVariableScope::<SourceFileMap, SourceFileMap>::destroy(&raw mut (*this).file_map_scope);
    }

    #[inline]
    pub unsafe fn compile(this: *mut Self, source: *const basic_string<i8>) {
        rt::object!(options = TorqueCompilerOptions::construct());
        <basic_string<i8>>::assign_str_2(&raw mut (*options).output_directory, rt::EMPTY.as_ptr());
        (*options).collect_language_server_data = true;
        (*options).force_assert_statements = true;
        rt::local!(result, TorqueCompilerResult);
        {
            rt::temp!(t, TorqueCompilerOptions);
            TorqueCompilerOptions::construct_copy(t.p(), options);
            compile_torque(result, source, t.live());
        }
        let _result = rt::guard(result);
        SourceFileMap::assign(
            ContextualVariable::<SourceFileMap, SourceFileMap>::get(),
            optional_2::<SourceFileMap, OptionalMoveBaseSourceFileMap>::deref_mut(&raw mut (*result).source_file_map),
        );
        LanguageServerData::assign_move(
            ContextualVariable::<LanguageServerData, LanguageServerData>::get(),
            &raw mut (*result).language_server_data,
        );
    }
}

impl rt::Destroy for TestCompiler {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestCompiler) { TestCompiler::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerGotoTypeDefinitionTest {
    pub base: Test,
}

impl LanguageServerGotoTypeDefinitionTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(basic_string<i8>, source = <basic_string<i8>>::construct_with_s(c"type void;\ntype never;\ntype T1 generates 'TNode<Object>';\ntype T2 generates 'TNode<Object>';\nmacro SomeMacro(a: T1, b: T2): T1 { return a; }".as_ptr(), rt::zeroed!(allocator<i8>)));
        rt::object!(compiler = TestCompiler::construct());
        TestCompiler::compile(compiler, source);
        // Find the definition for type 'T1' of argument 'a' on line 4.
        let id: SourceId = {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"dummy-filename.tq".as_ptr(), rt::zeroed!(allocator<i8>));
            SourceFileMap::get_source_id(t.live())
        };
        let mut maybe_position = LanguageServerData::find_definition(id, LineAndColumn::with_unknown_offset(4, 19));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(OptionalStorageBaseSourcePosition::has_value_3(
                        &raw const maybe_position.base.base.base.base.base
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/torque/ls-server-data-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        48,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"maybe_position.has_value()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_source_position(
                &raw mut gtest_ar,
                c"*maybe_position".as_ptr(),
                c"(SourcePosition{id, LineAndColumn::WithUnknownOffset(2, 5), LineAndColumn::WithUnknownOffset(2, 7)})"
                    .as_ptr(),
                optional::<SourcePosition>::deref_mut_2(&raw mut maybe_position),
                &SourcePosition {
                    source: id,
                    start: LineAndColumn::with_unknown_offset(2, 5),
                    end: LineAndColumn::with_unknown_offset(2, 7),
                },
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
                        c"../../test/unittests/torque/ls-server-data-unittest.cc".as_ptr(),
                        51,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Find the defintion for type 'T2' of argument 'b' on line 4.
        maybe_position = LanguageServerData::find_definition(id, LineAndColumn::with_unknown_offset(4, 26));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(OptionalStorageBaseSourcePosition::has_value_3(
                        &raw const maybe_position.base.base.base.base.base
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/torque/ls-server-data-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        56,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"maybe_position.has_value()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_source_position(
                &raw mut gtest_ar,
                c"*maybe_position".as_ptr(),
                c"(SourcePosition{id, LineAndColumn::WithUnknownOffset(3, 5), LineAndColumn::WithUnknownOffset(3, 7)})"
                    .as_ptr(),
                optional::<SourcePosition>::deref_mut_2(&raw mut maybe_position),
                &SourcePosition {
                    source: id,
                    start: LineAndColumn::with_unknown_offset(3, 5),
                    end: LineAndColumn::with_unknown_offset(3, 7),
                },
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
                        c"../../test/unittests/torque/ls-server-data-unittest.cc".as_ptr(),
                        59,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLanguageServerGotoTypeDefinitionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LanguageServer".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GotoTypeDefinition".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/torque/ls-server-data-unittest.cc".as_ptr(),
                33,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/torque/ls-server-data-unittest.cc".as_ptr(),
                33,
            ),
            UniquePtrLanguageServerGotoTypeDefinitionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LanguageServerGotoTypeDefinitionTest>>(TestFactoryImplVtable::<LanguageServerGotoTypeDefinitionTest>::new_language_server_goto_type_definition_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LanguageServerGotoTypeDefinitionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const LANGUAGE_SERVER_GOTO_TYPE_DEFINITION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerGotoTypeDefinitionTestVtable {
    pub destroy: unsafe fn(*mut LanguageServerGotoTypeDefinitionTest),
    pub delete: unsafe fn(*mut LanguageServerGotoTypeDefinitionTest),
    pub set_up: unsafe fn(*mut LanguageServerGotoTypeDefinitionTest),
    pub tear_down: unsafe fn(*mut LanguageServerGotoTypeDefinitionTest),
    pub test_body: unsafe fn(*mut LanguageServerGotoTypeDefinitionTest),
    pub setup: unsafe fn(*mut LanguageServerGotoTypeDefinitionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LANGUAGE_SERVER_GOTO_TYPE_DEFINITION_TEST_VTABLE: rt::Const<(
    rt::VTable<LanguageServerGotoTypeDefinitionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LanguageServerGotoTypeDefinitionTestVtable {
        destroy: LanguageServerGotoTypeDefinitionTest::destroy,
        delete: |p0| unsafe {
            LanguageServerGotoTypeDefinitionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LanguageServerGotoTypeDefinitionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerGotoTypeDefinitionExtendsTest {
    pub base: Test,
}

impl LanguageServerGotoTypeDefinitionExtendsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            basic_string<i8>,
            source = <basic_string<i8>>::construct_with_s(
                c"type void;\ntype never;\ntype T1 generates 'TNode<T1>';\ntype T2 extends T1 generates 'TNode<T2>';"
                    .as_ptr(),
                rt::zeroed!(allocator<i8>)
            )
        );
        rt::object!(compiler = TestCompiler::construct());
        TestCompiler::compile(compiler, source);
        // Find the definition for 'T1' of the extends clause on line 3.
        let id: SourceId = {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"dummy-filename.tq".as_ptr(), rt::zeroed!(allocator<i8>));
            SourceFileMap::get_source_id(t.live())
        };
        let mut maybe_position = LanguageServerData::find_definition(id, LineAndColumn::with_unknown_offset(3, 16));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(OptionalStorageBaseSourcePosition::has_value_3(
                        &raw const maybe_position.base.base.base.base.base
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/torque/ls-server-data-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        76,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"maybe_position.has_value()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_source_position(
                &raw mut gtest_ar,
                c"*maybe_position".as_ptr(),
                c"(SourcePosition{id, LineAndColumn::WithUnknownOffset(2, 5), LineAndColumn::WithUnknownOffset(2, 7)})"
                    .as_ptr(),
                optional::<SourcePosition>::deref_mut_2(&raw mut maybe_position),
                &SourcePosition {
                    source: id,
                    start: LineAndColumn::with_unknown_offset(2, 5),
                    end: LineAndColumn::with_unknown_offset(2, 7),
                },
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
                        c"../../test/unittests/torque/ls-server-data-unittest.cc".as_ptr(),
                        79,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static LANGUAGE_SERVER_GOTO_TYPE_DEFINITION_EXTENDS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_language_server_goto_type_definition_extends_test_test_info() {
    *LANGUAGE_SERVER_GOTO_TYPE_DEFINITION_EXTENDS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLanguageServerGotoTypeDefinitionExtendsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LanguageServer".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GotoTypeDefinitionExtends".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/torque/ls-server-data-unittest.cc".as_ptr(),
                62,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/torque/ls-server-data-unittest.cc".as_ptr(),
                62,
            ),
            UniquePtrLanguageServerGotoTypeDefinitionExtendsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LanguageServerGotoTypeDefinitionExtendsTest>>(TestFactoryImplVtable::<LanguageServerGotoTypeDefinitionExtendsTest>::new_language_server_goto_type_definition_extends_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LanguageServerGotoTypeDefinitionExtendsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const LANGUAGE_SERVER_GOTO_TYPE_DEFINITION_EXTENDS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerGotoTypeDefinitionExtendsTestVtable {
    pub destroy: unsafe fn(*mut LanguageServerGotoTypeDefinitionExtendsTest),
    pub delete: unsafe fn(*mut LanguageServerGotoTypeDefinitionExtendsTest),
    pub set_up: unsafe fn(*mut LanguageServerGotoTypeDefinitionExtendsTest),
    pub tear_down: unsafe fn(*mut LanguageServerGotoTypeDefinitionExtendsTest),
    pub test_body: unsafe fn(*mut LanguageServerGotoTypeDefinitionExtendsTest),
    pub setup: unsafe fn(*mut LanguageServerGotoTypeDefinitionExtendsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LANGUAGE_SERVER_GOTO_TYPE_DEFINITION_EXTENDS_TEST_VTABLE: rt::Const<(
    rt::VTable<LanguageServerGotoTypeDefinitionExtendsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LanguageServerGotoTypeDefinitionExtendsTestVtable {
        destroy: LanguageServerGotoTypeDefinitionExtendsTest::destroy,
        delete: |p0| unsafe {
            LanguageServerGotoTypeDefinitionExtendsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LanguageServerGotoTypeDefinitionExtendsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerGotoTypeDefinitionNoDataForFileTest {
    pub base: Test,
}

impl LanguageServerGotoTypeDefinitionNoDataForFileTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            server_data_scope = ContextualVariableScope::<LanguageServerData, LanguageServerData>::construct_3()
        );
        rt::object!(
            file_scope = ContextualVariableScope::<SourceFileMap, SourceFileMap>::construct_from_i8(
                rt::EMPTY.as_ptr() as *const [i8; 1]
            )
        );
        let test_id: SourceId = {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"test.tq".as_ptr(), rt::zeroed!(allocator<i8>));
            SourceFileMap::add_source(t.live())
        };
        // Regression test, this step should not crash.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new::<optional<SourcePosition>>(
                        &mut LanguageServerData::find_definition(test_id, LineAndColumn::with_unknown_offset(0, 0))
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
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/torque/ls-server-data-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        89,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"LanguageServerData::FindDefinition( test_id, LineAndColumn::WithUnknownOffset(0, 0))"
                                    .as_ptr(),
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

pub static LANGUAGE_SERVER_GOTO_TYPE_DEFINITION_NO_DATA_FOR_FILE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_language_server_goto_type_definition_no_data_for_file_test_test_info() {
    *LANGUAGE_SERVER_GOTO_TYPE_DEFINITION_NO_DATA_FOR_FILE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLanguageServerGotoTypeDefinitionNoDataForFileTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LanguageServer".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GotoTypeDefinitionNoDataForFile".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/torque/ls-server-data-unittest.cc".as_ptr(),
                82,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/torque/ls-server-data-unittest.cc".as_ptr(),
                82,
            ),
            UniquePtrLanguageServerGotoTypeDefinitionNoDataForFileTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LanguageServerGotoTypeDefinitionNoDataForFileTest>>(TestFactoryImplVtable::<LanguageServerGotoTypeDefinitionNoDataForFileTest>::new_language_server_goto_type_definition_no_data_for_file_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LanguageServerGotoTypeDefinitionNoDataForFileTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const LANGUAGE_SERVER_GOTO_TYPE_DEFINITION_NO_DATA_FOR_FILE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerGotoTypeDefinitionNoDataForFileTestVtable {
    pub destroy: unsafe fn(*mut LanguageServerGotoTypeDefinitionNoDataForFileTest),
    pub delete: unsafe fn(*mut LanguageServerGotoTypeDefinitionNoDataForFileTest),
    pub set_up: unsafe fn(*mut LanguageServerGotoTypeDefinitionNoDataForFileTest),
    pub tear_down: unsafe fn(*mut LanguageServerGotoTypeDefinitionNoDataForFileTest),
    pub test_body: unsafe fn(*mut LanguageServerGotoTypeDefinitionNoDataForFileTest),
    pub setup: unsafe fn(*mut LanguageServerGotoTypeDefinitionNoDataForFileTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LANGUAGE_SERVER_GOTO_TYPE_DEFINITION_NO_DATA_FOR_FILE_TEST_VTABLE: rt::Const<(
    rt::VTable<LanguageServerGotoTypeDefinitionNoDataForFileTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LanguageServerGotoTypeDefinitionNoDataForFileTestVtable {
        destroy: LanguageServerGotoTypeDefinitionNoDataForFileTest::destroy,
        delete: |p0| unsafe {
            LanguageServerGotoTypeDefinitionNoDataForFileTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LanguageServerGotoTypeDefinitionNoDataForFileTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// TODO(almuthanna): This test was skipped because it causes a crash when it is
// ran on Fuchsia. This issue should be solved later on
// Ticket: https://crbug.com/1028617

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerGotoLabelDefinitionInSignatureTest {
    pub base: Test,
}

impl LanguageServerGotoLabelDefinitionInSignatureTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(basic_string<i8>, source = <basic_string<i8>>::construct_with_s(c"type void;\ntype never;\nmacro Foo(): never labels Fail {\n  goto Fail;\n}\nmacro Bar(): void labels Bailout {\n  Foo() otherwise Bailout;\n}\n".as_ptr(), rt::zeroed!(allocator<i8>)));
        rt::object!(compiler = TestCompiler::construct());
        TestCompiler::compile(compiler, source);
        // Find the definition for 'Bailout' of the otherwise clause on line 6.
        let id: SourceId = {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"dummy-filename.tq".as_ptr(), rt::zeroed!(allocator<i8>));
            SourceFileMap::get_source_id(t.live())
        };
        let mut maybe_position = LanguageServerData::find_definition(id, LineAndColumn::with_unknown_offset(6, 18));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(OptionalStorageBaseSourcePosition::has_value_3(
                        &raw const maybe_position.base.base.base.base.base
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/torque/ls-server-data-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        114,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"maybe_position.has_value()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_source_position(&raw mut gtest_ar, c"*maybe_position".as_ptr(), c"(SourcePosition{id, LineAndColumn::WithUnknownOffset(5, 25), LineAndColumn::WithUnknownOffset(5, 32)})".as_ptr(), optional::<SourcePosition>::deref_mut_2(&raw mut maybe_position), &SourcePosition { source: id, start: LineAndColumn::with_unknown_offset(5, 25), end: LineAndColumn::with_unknown_offset(5, 32) });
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
                        c"../../test/unittests/torque/ls-server-data-unittest.cc".as_ptr(),
                        117,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static LANGUAGE_SERVER_GOTO_LABEL_DEFINITION_IN_SIGNATURE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_language_server_goto_label_definition_in_signature_test_test_info() {
    *LANGUAGE_SERVER_GOTO_LABEL_DEFINITION_IN_SIGNATURE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLanguageServerGotoLabelDefinitionInSignatureTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LanguageServer".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GotoLabelDefinitionInSignature".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/torque/ls-server-data-unittest.cc".as_ptr(),
                96,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/torque/ls-server-data-unittest.cc".as_ptr(),
                96,
            ),
            UniquePtrLanguageServerGotoLabelDefinitionInSignatureTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LanguageServerGotoLabelDefinitionInSignatureTest>>(TestFactoryImplVtable::<LanguageServerGotoLabelDefinitionInSignatureTest>::new_language_server_goto_label_definition_in_signature_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LanguageServerGotoLabelDefinitionInSignatureTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const LANGUAGE_SERVER_GOTO_LABEL_DEFINITION_IN_SIGNATURE_TEST_VTABLE.0.0.slots as *const rt::Table;
        // TODO(almuthanna): This test was skipped because it causes a crash when it is
        // ran on Fuchsia. This issue should be solved later on
        // Ticket: https://crbug.com/1028617
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerGotoLabelDefinitionInSignatureTestVtable {
    pub destroy: unsafe fn(*mut LanguageServerGotoLabelDefinitionInSignatureTest),
    pub delete: unsafe fn(*mut LanguageServerGotoLabelDefinitionInSignatureTest),
    pub set_up: unsafe fn(*mut LanguageServerGotoLabelDefinitionInSignatureTest),
    pub tear_down: unsafe fn(*mut LanguageServerGotoLabelDefinitionInSignatureTest),
    pub test_body: unsafe fn(*mut LanguageServerGotoLabelDefinitionInSignatureTest),
    pub setup: unsafe fn(*mut LanguageServerGotoLabelDefinitionInSignatureTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LANGUAGE_SERVER_GOTO_LABEL_DEFINITION_IN_SIGNATURE_TEST_VTABLE: rt::Const<(
    rt::VTable<LanguageServerGotoLabelDefinitionInSignatureTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LanguageServerGotoLabelDefinitionInSignatureTestVtable {
        destroy: LanguageServerGotoLabelDefinitionInSignatureTest::destroy,
        delete: |p0| unsafe {
            LanguageServerGotoLabelDefinitionInSignatureTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LanguageServerGotoLabelDefinitionInSignatureTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerGotoLabelDefinitionInTryBlockTest {
    pub base: Test,
}

impl LanguageServerGotoLabelDefinitionInTryBlockTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(basic_string<i8>, source = <basic_string<i8>>::construct_with_s(c"type void;\ntype never;\nmacro Foo(): never labels Fail {\n  goto Fail;\n}\nmacro Bar(): void {\n  try { Foo() otherwise Bailout; }\n  label Bailout {}\n}\n".as_ptr(), rt::zeroed!(allocator<i8>)));
        rt::object!(compiler = TestCompiler::construct());
        TestCompiler::compile(compiler, source);
        // Find the definition for 'Bailout' of the otherwise clause on line 6.
        let id: SourceId = {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"dummy-filename.tq".as_ptr(), rt::zeroed!(allocator<i8>));
            SourceFileMap::get_source_id(t.live())
        };
        let mut maybe_position = LanguageServerData::find_definition(id, LineAndColumn::with_unknown_offset(6, 25));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(OptionalStorageBaseSourcePosition::has_value_3(
                        &raw const maybe_position.base.base.base.base.base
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/torque/ls-server-data-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        140,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"maybe_position.has_value()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_source_position(&raw mut gtest_ar, c"*maybe_position".as_ptr(), c"(SourcePosition{id, LineAndColumn::WithUnknownOffset(7, 8), LineAndColumn::WithUnknownOffset(7, 15)})".as_ptr(), optional::<SourcePosition>::deref_mut_2(&raw mut maybe_position), &SourcePosition { source: id, start: LineAndColumn::with_unknown_offset(7, 8), end: LineAndColumn::with_unknown_offset(7, 15) });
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
                        c"../../test/unittests/torque/ls-server-data-unittest.cc".as_ptr(),
                        143,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static LANGUAGE_SERVER_GOTO_LABEL_DEFINITION_IN_TRY_BLOCK_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_language_server_goto_label_definition_in_try_block_test_test_info() {
    *LANGUAGE_SERVER_GOTO_LABEL_DEFINITION_IN_TRY_BLOCK_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLanguageServerGotoLabelDefinitionInTryBlockTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LanguageServer".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GotoLabelDefinitionInTryBlock".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/torque/ls-server-data-unittest.cc".as_ptr(),
                121,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/torque/ls-server-data-unittest.cc".as_ptr(),
                121,
            ),
            UniquePtrLanguageServerGotoLabelDefinitionInTryBlockTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LanguageServerGotoLabelDefinitionInTryBlockTest>>(TestFactoryImplVtable::<LanguageServerGotoLabelDefinitionInTryBlockTest>::new_language_server_goto_label_definition_in_try_block_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LanguageServerGotoLabelDefinitionInTryBlockTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const LANGUAGE_SERVER_GOTO_LABEL_DEFINITION_IN_TRY_BLOCK_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerGotoLabelDefinitionInTryBlockTestVtable {
    pub destroy: unsafe fn(*mut LanguageServerGotoLabelDefinitionInTryBlockTest),
    pub delete: unsafe fn(*mut LanguageServerGotoLabelDefinitionInTryBlockTest),
    pub set_up: unsafe fn(*mut LanguageServerGotoLabelDefinitionInTryBlockTest),
    pub tear_down: unsafe fn(*mut LanguageServerGotoLabelDefinitionInTryBlockTest),
    pub test_body: unsafe fn(*mut LanguageServerGotoLabelDefinitionInTryBlockTest),
    pub setup: unsafe fn(*mut LanguageServerGotoLabelDefinitionInTryBlockTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LANGUAGE_SERVER_GOTO_LABEL_DEFINITION_IN_TRY_BLOCK_TEST_VTABLE: rt::Const<(
    rt::VTable<LanguageServerGotoLabelDefinitionInTryBlockTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LanguageServerGotoLabelDefinitionInTryBlockTestVtable {
        destroy: LanguageServerGotoLabelDefinitionInTryBlockTest::destroy,
        delete: |p0| unsafe {
            LanguageServerGotoLabelDefinitionInTryBlockTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LanguageServerGotoLabelDefinitionInTryBlockTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// TODO(almuthanna): This test was skipped because it causes a crash when it is
// ran on Fuchsia. This issue should be solved later on
// Ticket: https://crbug.com/1028617

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerGotoDefinitionClassSuperTypeTest {
    pub base: Test,
}

impl LanguageServerGotoDefinitionClassSuperTypeTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(basic_string<i8>, source = <basic_string<i8>>::construct_with_s(c"type void;\ntype never;\ntype Tagged generates 'TNode<Object>' constexpr 'ObjectPtr';\nextern class HeapObject extends Tagged {}".as_ptr(), rt::zeroed!(allocator<i8>)));
        rt::object!(compiler = TestCompiler::construct());
        TestCompiler::compile(compiler, source);
        // Find the definition for 'Tagged' of the 'extends' on line 3.
        let id: SourceId = {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"dummy-filename.tq".as_ptr(), rt::zeroed!(allocator<i8>));
            SourceFileMap::get_source_id(t.live())
        };
        let mut maybe_position = LanguageServerData::find_definition(id, LineAndColumn::with_unknown_offset(3, 33));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(OptionalStorageBaseSourcePosition::has_value_3(
                        &raw const maybe_position.base.base.base.base.base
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/torque/ls-server-data-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        164,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"maybe_position.has_value()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_source_position(&raw mut gtest_ar, c"*maybe_position".as_ptr(), c"(SourcePosition{id, LineAndColumn::WithUnknownOffset(2, 5), LineAndColumn::WithUnknownOffset(2, 11)})".as_ptr(), optional::<SourcePosition>::deref_mut_2(&raw mut maybe_position), &SourcePosition { source: id, start: LineAndColumn::with_unknown_offset(2, 5), end: LineAndColumn::with_unknown_offset(2, 11) });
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
                        c"../../test/unittests/torque/ls-server-data-unittest.cc".as_ptr(),
                        167,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static LANGUAGE_SERVER_GOTO_DEFINITION_CLASS_SUPER_TYPE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_language_server_goto_definition_class_super_type_test_test_info() {
    *LANGUAGE_SERVER_GOTO_DEFINITION_CLASS_SUPER_TYPE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLanguageServerGotoDefinitionClassSuperTypeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LanguageServer".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GotoDefinitionClassSuperType".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/torque/ls-server-data-unittest.cc".as_ptr(),
                150,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/torque/ls-server-data-unittest.cc".as_ptr(),
                150,
            ),
            UniquePtrLanguageServerGotoDefinitionClassSuperTypeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LanguageServerGotoDefinitionClassSuperTypeTest>>(TestFactoryImplVtable::<LanguageServerGotoDefinitionClassSuperTypeTest>::new_language_server_goto_definition_class_super_type_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LanguageServerGotoDefinitionClassSuperTypeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const LANGUAGE_SERVER_GOTO_DEFINITION_CLASS_SUPER_TYPE_TEST_VTABLE.0.0.slots as *const rt::Table;
        // TODO(almuthanna): This test was skipped because it causes a crash when it is
        // ran on Fuchsia. This issue should be solved later on
        // Ticket: https://crbug.com/1028617
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerGotoDefinitionClassSuperTypeTestVtable {
    pub destroy: unsafe fn(*mut LanguageServerGotoDefinitionClassSuperTypeTest),
    pub delete: unsafe fn(*mut LanguageServerGotoDefinitionClassSuperTypeTest),
    pub set_up: unsafe fn(*mut LanguageServerGotoDefinitionClassSuperTypeTest),
    pub tear_down: unsafe fn(*mut LanguageServerGotoDefinitionClassSuperTypeTest),
    pub test_body: unsafe fn(*mut LanguageServerGotoDefinitionClassSuperTypeTest),
    pub setup: unsafe fn(*mut LanguageServerGotoDefinitionClassSuperTypeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LANGUAGE_SERVER_GOTO_DEFINITION_CLASS_SUPER_TYPE_TEST_VTABLE: rt::Const<(
    rt::VTable<LanguageServerGotoDefinitionClassSuperTypeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LanguageServerGotoDefinitionClassSuperTypeTestVtable {
        destroy: LanguageServerGotoDefinitionClassSuperTypeTest::destroy,
        delete: |p0| unsafe {
            LanguageServerGotoDefinitionClassSuperTypeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LanguageServerGotoDefinitionClassSuperTypeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerGotoLabelDefinitionInSignatureGotoStmtTest {
    pub base: Test,
}

impl LanguageServerGotoLabelDefinitionInSignatureGotoStmtTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            basic_string<i8>,
            source = <basic_string<i8>>::construct_with_s(
                c"type void;\ntype never;\nmacro Foo(): never labels Fail {\n  goto Fail;\n}\n".as_ptr(),
                rt::zeroed!(allocator<i8>)
            )
        );
        rt::object!(compiler = TestCompiler::construct());
        TestCompiler::compile(compiler, source);
        // Find the definition for 'Fail' of the goto statement on line 3.
        let id: SourceId = {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"dummy-filename.tq".as_ptr(), rt::zeroed!(allocator<i8>));
            SourceFileMap::get_source_id(t.live())
        };
        let mut maybe_position = LanguageServerData::find_definition(id, LineAndColumn::with_unknown_offset(3, 7));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(OptionalStorageBaseSourcePosition::has_value_3(
                        &raw const maybe_position.base.base.base.base.base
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/torque/ls-server-data-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        186,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"maybe_position.has_value()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_source_position(&raw mut gtest_ar, c"*maybe_position".as_ptr(), c"(SourcePosition{id, LineAndColumn::WithUnknownOffset(2, 26), LineAndColumn::WithUnknownOffset(2, 30)})".as_ptr(), optional::<SourcePosition>::deref_mut_2(&raw mut maybe_position), &SourcePosition { source: id, start: LineAndColumn::with_unknown_offset(2, 26), end: LineAndColumn::with_unknown_offset(2, 30) });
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
                        c"../../test/unittests/torque/ls-server-data-unittest.cc".as_ptr(),
                        189,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static LANGUAGE_SERVER_GOTO_LABEL_DEFINITION_IN_SIGNATURE_GOTO_STMT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_language_server_goto_label_definition_in_signature_goto_stmt_test_test_info() {
    *LANGUAGE_SERVER_GOTO_LABEL_DEFINITION_IN_SIGNATURE_GOTO_STMT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLanguageServerGotoLabelDefinitionInSignatureGotoStmtTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LanguageServer".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GotoLabelDefinitionInSignatureGotoStmt".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/torque/ls-server-data-unittest.cc".as_ptr(),
                171,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/torque/ls-server-data-unittest.cc".as_ptr(),
                171,
            ),
            UniquePtrLanguageServerGotoLabelDefinitionInSignatureGotoStmtTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LanguageServerGotoLabelDefinitionInSignatureGotoStmtTest>>(TestFactoryImplVtable::<LanguageServerGotoLabelDefinitionInSignatureGotoStmtTest>::new_language_server_goto_label_definition_in_signature_goto_stmt_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LanguageServerGotoLabelDefinitionInSignatureGotoStmtTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const LANGUAGE_SERVER_GOTO_LABEL_DEFINITION_IN_SIGNATURE_GOTO_STMT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerGotoLabelDefinitionInSignatureGotoStmtTestVtable {
    pub destroy: unsafe fn(*mut LanguageServerGotoLabelDefinitionInSignatureGotoStmtTest),
    pub delete: unsafe fn(*mut LanguageServerGotoLabelDefinitionInSignatureGotoStmtTest),
    pub set_up: unsafe fn(*mut LanguageServerGotoLabelDefinitionInSignatureGotoStmtTest),
    pub tear_down: unsafe fn(*mut LanguageServerGotoLabelDefinitionInSignatureGotoStmtTest),
    pub test_body: unsafe fn(*mut LanguageServerGotoLabelDefinitionInSignatureGotoStmtTest),
    pub setup:
        unsafe fn(*mut LanguageServerGotoLabelDefinitionInSignatureGotoStmtTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LANGUAGE_SERVER_GOTO_LABEL_DEFINITION_IN_SIGNATURE_GOTO_STMT_TEST_VTABLE: rt::Const<(
    rt::VTable<LanguageServerGotoLabelDefinitionInSignatureGotoStmtTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LanguageServerGotoLabelDefinitionInSignatureGotoStmtTestVtable {
        destroy: LanguageServerGotoLabelDefinitionInSignatureGotoStmtTest::destroy,
        delete: |p0| unsafe {
            LanguageServerGotoLabelDefinitionInSignatureGotoStmtTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LanguageServerGotoLabelDefinitionInSignatureGotoStmtTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerGotoLabelDefinitionInTryBlockGotoTest {
    pub base: Test,
}

impl LanguageServerGotoLabelDefinitionInTryBlockGotoTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            basic_string<i8>,
            source = <basic_string<i8>>::construct_with_s(
                c"type void;\ntype never;\nmacro Bar(): void {\n  try { goto Bailout; }\n  label Bailout {}\n}\n"
                    .as_ptr(),
                rt::zeroed!(allocator<i8>)
            )
        );
        rt::object!(compiler = TestCompiler::construct());
        TestCompiler::compile(compiler, source);
        // Find the definition for 'Bailout' of the goto statement on line 3.
        let id: SourceId = {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"dummy-filename.tq".as_ptr(), rt::zeroed!(allocator<i8>));
            SourceFileMap::get_source_id(t.live())
        };
        let mut maybe_position = LanguageServerData::find_definition(id, LineAndColumn::with_unknown_offset(3, 13));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(OptionalStorageBaseSourcePosition::has_value_3(
                        &raw const maybe_position.base.base.base.base.base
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/torque/ls-server-data-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        208,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"maybe_position.has_value()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_source_position(&raw mut gtest_ar, c"*maybe_position".as_ptr(), c"(SourcePosition{id, LineAndColumn::WithUnknownOffset(4, 8), LineAndColumn::WithUnknownOffset(4, 15)})".as_ptr(), optional::<SourcePosition>::deref_mut_2(&raw mut maybe_position), &SourcePosition { source: id, start: LineAndColumn::with_unknown_offset(4, 8), end: LineAndColumn::with_unknown_offset(4, 15) });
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
                        c"../../test/unittests/torque/ls-server-data-unittest.cc".as_ptr(),
                        211,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static LANGUAGE_SERVER_GOTO_LABEL_DEFINITION_IN_TRY_BLOCK_GOTO_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_language_server_goto_label_definition_in_try_block_goto_test_test_info() {
    *LANGUAGE_SERVER_GOTO_LABEL_DEFINITION_IN_TRY_BLOCK_GOTO_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLanguageServerGotoLabelDefinitionInTryBlockGotoTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LanguageServer".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GotoLabelDefinitionInTryBlockGoto".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/torque/ls-server-data-unittest.cc".as_ptr(),
                192,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/torque/ls-server-data-unittest.cc".as_ptr(),
                192,
            ),
            UniquePtrLanguageServerGotoLabelDefinitionInTryBlockGotoTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LanguageServerGotoLabelDefinitionInTryBlockGotoTest>>(TestFactoryImplVtable::<LanguageServerGotoLabelDefinitionInTryBlockGotoTest>::new_language_server_goto_label_definition_in_try_block_goto_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LanguageServerGotoLabelDefinitionInTryBlockGotoTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const LANGUAGE_SERVER_GOTO_LABEL_DEFINITION_IN_TRY_BLOCK_GOTO_TEST_VTABLE.0.0.slots
            as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerGotoLabelDefinitionInTryBlockGotoTestVtable {
    pub destroy: unsafe fn(*mut LanguageServerGotoLabelDefinitionInTryBlockGotoTest),
    pub delete: unsafe fn(*mut LanguageServerGotoLabelDefinitionInTryBlockGotoTest),
    pub set_up: unsafe fn(*mut LanguageServerGotoLabelDefinitionInTryBlockGotoTest),
    pub tear_down: unsafe fn(*mut LanguageServerGotoLabelDefinitionInTryBlockGotoTest),
    pub test_body: unsafe fn(*mut LanguageServerGotoLabelDefinitionInTryBlockGotoTest),
    pub setup:
        unsafe fn(*mut LanguageServerGotoLabelDefinitionInTryBlockGotoTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LANGUAGE_SERVER_GOTO_LABEL_DEFINITION_IN_TRY_BLOCK_GOTO_TEST_VTABLE: rt::Const<(
    rt::VTable<LanguageServerGotoLabelDefinitionInTryBlockGotoTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LanguageServerGotoLabelDefinitionInTryBlockGotoTestVtable {
        destroy: LanguageServerGotoLabelDefinitionInTryBlockGotoTest::destroy,
        delete: |p0| unsafe {
            LanguageServerGotoLabelDefinitionInTryBlockGotoTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LanguageServerGotoLabelDefinitionInTryBlockGotoTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerGotoLabelDefinitionGotoInOtherwiseTest {
    pub base: Test,
}

impl LanguageServerGotoLabelDefinitionGotoInOtherwiseTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(basic_string<i8>, source = <basic_string<i8>>::construct_with_s(c"type void;\ntype never;\nmacro Foo(): never labels Fail {\n  goto Fail;\n}\nmacro Bar(): void {\n  try { Foo() otherwise goto Bailout; }\n  label Bailout {}\n}\n".as_ptr(), rt::zeroed!(allocator<i8>)));
        rt::object!(compiler = TestCompiler::construct());
        TestCompiler::compile(compiler, source);
        // Find the definition for 'Bailout' of the otherwise clause on line 6.
        let id: SourceId = {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"dummy-filename.tq".as_ptr(), rt::zeroed!(allocator<i8>));
            SourceFileMap::get_source_id(t.live())
        };
        let mut maybe_position = LanguageServerData::find_definition(id, LineAndColumn::with_unknown_offset(6, 30));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(OptionalStorageBaseSourcePosition::has_value_3(
                        &raw const maybe_position.base.base.base.base.base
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/torque/ls-server-data-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        233,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"maybe_position.has_value()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_source_position(&raw mut gtest_ar, c"*maybe_position".as_ptr(), c"(SourcePosition{id, LineAndColumn::WithUnknownOffset(7, 8), LineAndColumn::WithUnknownOffset(7, 15)})".as_ptr(), optional::<SourcePosition>::deref_mut_2(&raw mut maybe_position), &SourcePosition { source: id, start: LineAndColumn::with_unknown_offset(7, 8), end: LineAndColumn::with_unknown_offset(7, 15) });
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
                        c"../../test/unittests/torque/ls-server-data-unittest.cc".as_ptr(),
                        236,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static LANGUAGE_SERVER_GOTO_LABEL_DEFINITION_GOTO_IN_OTHERWISE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_language_server_goto_label_definition_goto_in_otherwise_test_test_info() {
    *LANGUAGE_SERVER_GOTO_LABEL_DEFINITION_GOTO_IN_OTHERWISE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLanguageServerGotoLabelDefinitionGotoInOtherwiseTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LanguageServer".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GotoLabelDefinitionGotoInOtherwise".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/torque/ls-server-data-unittest.cc".as_ptr(),
                214,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/torque/ls-server-data-unittest.cc".as_ptr(),
                214,
            ),
            UniquePtrLanguageServerGotoLabelDefinitionGotoInOtherwiseTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LanguageServerGotoLabelDefinitionGotoInOtherwiseTest>>(TestFactoryImplVtable::<LanguageServerGotoLabelDefinitionGotoInOtherwiseTest>::new_language_server_goto_label_definition_goto_in_otherwise_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LanguageServerGotoLabelDefinitionGotoInOtherwiseTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const LANGUAGE_SERVER_GOTO_LABEL_DEFINITION_GOTO_IN_OTHERWISE_TEST_VTABLE.0.0.slots
            as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerGotoLabelDefinitionGotoInOtherwiseTestVtable {
    pub destroy: unsafe fn(*mut LanguageServerGotoLabelDefinitionGotoInOtherwiseTest),
    pub delete: unsafe fn(*mut LanguageServerGotoLabelDefinitionGotoInOtherwiseTest),
    pub set_up: unsafe fn(*mut LanguageServerGotoLabelDefinitionGotoInOtherwiseTest),
    pub tear_down: unsafe fn(*mut LanguageServerGotoLabelDefinitionGotoInOtherwiseTest),
    pub test_body: unsafe fn(*mut LanguageServerGotoLabelDefinitionGotoInOtherwiseTest),
    pub setup:
        unsafe fn(*mut LanguageServerGotoLabelDefinitionGotoInOtherwiseTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LANGUAGE_SERVER_GOTO_LABEL_DEFINITION_GOTO_IN_OTHERWISE_TEST_VTABLE: rt::Const<(
    rt::VTable<LanguageServerGotoLabelDefinitionGotoInOtherwiseTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LanguageServerGotoLabelDefinitionGotoInOtherwiseTestVtable {
        destroy: LanguageServerGotoLabelDefinitionGotoInOtherwiseTest::destroy,
        delete: |p0| unsafe {
            LanguageServerGotoLabelDefinitionGotoInOtherwiseTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LanguageServerGotoLabelDefinitionGotoInOtherwiseTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerSymbolsArePopulatedTest {
    pub base: Test,
}

impl LanguageServerSymbolsArePopulatedTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Small test to ensure that the GlobalContext is correctly set in
        // the LanguageServerData class and declarables are sorted into the
        // SymbolsMap.
        rt::object!(basic_string<i8>, source = <basic_string<i8>>::construct_with_s(c"\n      type void;\n      type never;\n\n      macro Foo(): never labels Fail {\n        goto Fail;\n      }\n  ".as_ptr(), rt::zeroed!(allocator<i8>)));
        rt::object!(compiler = TestCompiler::construct());
        TestCompiler::compile(compiler, source);
        let id: SourceId = {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"dummy-filename.tq".as_ptr(), rt::zeroed!(allocator<i8>));
            SourceFileMap::get_source_id(t.live())
        };
        let symbols = LanguageServerData::symbols_for_source_id(id);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(VectorDeclarablePtrAllocator::empty(symbols)),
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/torque/ls-server-data-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        257,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"symbols.empty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
    }
}

pub static LANGUAGE_SERVER_SYMBOLS_ARE_POPULATED_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_language_server_symbols_are_populated_test_test_info() {
    *LANGUAGE_SERVER_SYMBOLS_ARE_POPULATED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLanguageServerSymbolsArePopulatedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LanguageServer".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SymbolsArePopulated".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/torque/ls-server-data-unittest.cc".as_ptr(),
                239,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/torque/ls-server-data-unittest.cc".as_ptr(),
                239,
            ),
            UniquePtrLanguageServerSymbolsArePopulatedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LanguageServerSymbolsArePopulatedTest>>(TestFactoryImplVtable::<LanguageServerSymbolsArePopulatedTest>::new_language_server_symbols_are_populated_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LanguageServerSymbolsArePopulatedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const LANGUAGE_SERVER_SYMBOLS_ARE_POPULATED_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerSymbolsArePopulatedTestVtable {
    pub destroy: unsafe fn(*mut LanguageServerSymbolsArePopulatedTest),
    pub delete: unsafe fn(*mut LanguageServerSymbolsArePopulatedTest),
    pub set_up: unsafe fn(*mut LanguageServerSymbolsArePopulatedTest),
    pub tear_down: unsafe fn(*mut LanguageServerSymbolsArePopulatedTest),
    pub test_body: unsafe fn(*mut LanguageServerSymbolsArePopulatedTest),
    pub setup: unsafe fn(*mut LanguageServerSymbolsArePopulatedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LANGUAGE_SERVER_SYMBOLS_ARE_POPULATED_TEST_VTABLE: rt::Const<(
    rt::VTable<LanguageServerSymbolsArePopulatedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LanguageServerSymbolsArePopulatedTestVtable {
        destroy: LanguageServerSymbolsArePopulatedTest::destroy,
        delete: |p0| unsafe {
            LanguageServerSymbolsArePopulatedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LanguageServerSymbolsArePopulatedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
