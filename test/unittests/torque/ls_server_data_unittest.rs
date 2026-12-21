// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/torque/ls-server-data-unittest.cc

use std::ptr;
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
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::base::contextual::{ContextualVariable, ContextualVariableScope};
use crate::src::torque::server_data::LanguageServerData;
use crate::src::torque::source_positions::{LineAndColumn, SourceFileMap, SourcePosition};
use crate::src::torque::torque_compiler::{TorqueCompilerOptions, TorqueCompilerResult, compile_torque};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, assert_false_2, assert_true, expect_eq, expect_eq_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, get_test_type_id, make_and_register_test_info,
};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestCompiler {
    pub file_map_scope: ContextualVariableScope<SourceFileMap, SourceFileMap>,
    pub server_data_scope: ContextualVariableScope<LanguageServerData, LanguageServerData>,
}

impl TestCompiler {
    #[inline]
    pub unsafe fn construct(&self) {
        self.file_map_scope.construct(Ptr::new(rt::EMPTY.as_ptr() as *mut [i8; 1]));
        self.server_data_scope.construct();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.server_data_scope.destroy_language_server_data();
        self.file_map_scope.destroy_source_file_map();
    }

    #[inline]
    pub unsafe fn compile(&self, source: Ptr<string>) {
        rt::object!(options = TorqueCompilerOptions::construct());
        options.output_directory.assign_str_2(Ptr::new(rt::EMPTY.as_ptr()));
        options.m().collect_language_server_data = true;
        options.m().force_assert_statements = true;
        rt::local!(result, TorqueCompilerResult);
        {
            rt::object!(t = TorqueCompilerOptions::construct_copy(options));
            compile_torque(result, source, t);
        }
        let _result = rt::guard(result);
        ContextualVariable::<SourceFileMap, SourceFileMap>::get().assign(result.source_file_map.deref_mut());
        ContextualVariable::<LanguageServerData, LanguageServerData>::get()
            .assign_move(result.language_server_data.p());
    }
}

impl rt::Destroy for TestCompiler {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestCompiler) { TestCompiler::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerGotoTypeDefinitionTest {
    pub base: Test,
}

rt::derives!(LanguageServerGotoTypeDefinitionTest, base: Test);

impl LanguageServerGotoTypeDefinitionTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(string, source = string::with_value(c"type void;\ntype never;\ntype T1 generates 'TNode<Object>';\ntype T2 generates 'TNode<Object>';\nmacro SomeMacro(a: T1, b: T2): T1 { return a; }".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(compiler = TestCompiler::construct());
        compiler.compile(source.p());
        // Find the definition for type 'T1' of argument 'a' on line 4.
        let id = SourceFileMap::get_source_id(Ptr::to(
            &mut rt::scoped(string::with_value(c"dummy-filename.tq".p(), rt::zeroed!(allocator<i8>))).0,
        ));
        let mut maybe_position = LanguageServerData::find_definition(id, LineAndColumn::with_unknown_offset(4, 19));
        assert_true!(
            maybe_position.base.has_value_2(),
            c"../../test/unittests/torque/ls-server-data-unittest.cc",
            c"maybe_position.has_value()",
            48
        );
        expect_eq!(
            maybe_position.deref_mut(),
            Ptr::to(&mut SourcePosition {
                source: id,
                start: LineAndColumn::with_unknown_offset(2, 5),
                end: LineAndColumn::with_unknown_offset(2, 7)
            }),
            SourcePosition,
            SourcePosition,
            c"*maybe_position",
            c"(SourcePosition{id, LineAndColumn::WithUnknownOffset(2, 5), LineAndColumn::WithUnknownOffset(2, 7)})",
            c"../../test/unittests/torque/ls-server-data-unittest.cc",
            51
        );
        // Find the defintion for type 'T2' of argument 'b' on line 4.
        maybe_position = LanguageServerData::find_definition(id, LineAndColumn::with_unknown_offset(4, 26));
        assert_true!(
            maybe_position.base.has_value_2(),
            c"../../test/unittests/torque/ls-server-data-unittest.cc",
            c"maybe_position.has_value()",
            56
        );
        expect_eq_2!(
            maybe_position.deref_mut(),
            Ptr::to(&mut SourcePosition {
                source: id,
                start: LineAndColumn::with_unknown_offset(3, 5),
                end: LineAndColumn::with_unknown_offset(3, 7)
            }),
            SourcePosition,
            SourcePosition,
            c"*maybe_position",
            c"(SourcePosition{id, LineAndColumn::WithUnknownOffset(3, 5), LineAndColumn::WithUnknownOffset(3, 7)})",
            c"../../test/unittests/torque/ls-server-data-unittest.cc",
            59
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LanguageServer".p(), rt::zeroed!(allocator<i8>))).0), c"GotoTypeDefinition".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/ls-server-data-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 33)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/ls-server-data-unittest.cc".p(), 33), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/ls-server-data-unittest.cc".p(), 33), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLanguageServerGotoTypeDefinitionTest>(TestFactoryImpl::<LanguageServerGotoTypeDefinitionTest>::new_language_server_goto_type_definition_test())).0).release().cast())
    };
}

impl LanguageServerGotoTypeDefinitionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(LANGUAGE_SERVER_GOTO_TYPE_DEFINITION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: LanguageServerGotoTypeDefinitionTestVtable {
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
pub struct LanguageServerGotoTypeDefinitionExtendsTest {
    pub base: Test,
}

rt::derives!(LanguageServerGotoTypeDefinitionExtendsTest, base: Test);

impl LanguageServerGotoTypeDefinitionExtendsTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            string,
            source = string::with_value(
                c"type void;\ntype never;\ntype T1 generates 'TNode<T1>';\ntype T2 extends T1 generates 'TNode<T2>';"
                    .p(),
                rt::zeroed!(allocator<i8>)
            )
        );
        rt::object!(compiler = TestCompiler::construct());
        compiler.compile(source.p());
        // Find the definition for 'T1' of the extends clause on line 3.
        let id = SourceFileMap::get_source_id(Ptr::to(
            &mut rt::scoped(string::with_value(c"dummy-filename.tq".p(), rt::zeroed!(allocator<i8>))).0,
        ));
        let maybe_position = LanguageServerData::find_definition(id, LineAndColumn::with_unknown_offset(3, 16));
        assert_true!(
            maybe_position.base.has_value_2(),
            c"../../test/unittests/torque/ls-server-data-unittest.cc",
            c"maybe_position.has_value()",
            76
        );
        expect_eq_2!(
            maybe_position.deref_mut(),
            Ptr::to(&mut SourcePosition {
                source: id,
                start: LineAndColumn::with_unknown_offset(2, 5),
                end: LineAndColumn::with_unknown_offset(2, 7)
            }),
            SourcePosition,
            SourcePosition,
            c"*maybe_position",
            c"(SourcePosition{id, LineAndColumn::WithUnknownOffset(2, 5), LineAndColumn::WithUnknownOffset(2, 7)})",
            c"../../test/unittests/torque/ls-server-data-unittest.cc",
            79
        );
    }
}

pub static LANGUAGE_SERVER_GOTO_TYPE_DEFINITION_EXTENDS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_language_server_goto_type_definition_extends_test_test_info() {
    *LANGUAGE_SERVER_GOTO_TYPE_DEFINITION_EXTENDS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LanguageServer".p(), rt::zeroed!(allocator<i8>))).0), c"GotoTypeDefinitionExtends".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/ls-server-data-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 62)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/ls-server-data-unittest.cc".p(), 62), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/ls-server-data-unittest.cc".p(), 62), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLanguageServerGotoTypeDefinitionExtendsTest>(TestFactoryImpl::<LanguageServerGotoTypeDefinitionExtendsTest>::new_language_server_goto_type_definition_extends_test())).0).release().cast())
    };
}

impl LanguageServerGotoTypeDefinitionExtendsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(LANGUAGE_SERVER_GOTO_TYPE_DEFINITION_EXTENDS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: LanguageServerGotoTypeDefinitionExtendsTestVtable {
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
pub struct LanguageServerGotoTypeDefinitionNoDataForFileTest {
    pub base: Test,
}

rt::derives!(LanguageServerGotoTypeDefinitionNoDataForFileTest, base: Test);

impl LanguageServerGotoTypeDefinitionNoDataForFileTest {
    pub unsafe fn test_body(&self) {
        rt::object!(server_data_scope = ContextualVariableScope::<LanguageServerData, LanguageServerData>::construct());
        rt::object!(
            file_scope = ContextualVariableScope::<SourceFileMap, SourceFileMap>::construct(Ptr::new(
                rt::EMPTY.as_ptr() as *mut [i8; 1]
            ))
        );
        let test_id = SourceFileMap::add_source(Ptr::to(
            &mut rt::scoped(string::with_value(c"test.tq".p(), rt::zeroed!(allocator<i8>))).0,
        ));
        // Regression test, this step should not crash.
        rt::scoped!(
            AssertionResultExpectation,
            gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::from_source_position(Ptr::to(
                    &mut LanguageServerData::find_definition(test_id, LineAndColumn::with_unknown_offset(0, 0))
                )),
                expected_result: false
            }
        );
        if !gtest_are_.to_bool() {
            rt::object!(t = Message::construct());
            let a = string_view::of(c"../../test/unittests/torque/ls-server-data-unittest.cc");
            rt::object!(
                string,
                t_2 = get_bool_assertion_failure_message(
                    gtest_are_.assertion_result.p(),
                    c"LanguageServerData::FindDefinition( test_id, LineAndColumn::WithUnknownOffset(0, 0))".p(),
                    c"true".p(),
                    c"false".p()
                )
            );
            rt::object!(
                t_3 = AssertHelper::construct_string_view(
                    TestPartResultType::NonFatalFailure,
                    a,
                    89,
                    t_2.to_basic_string_view()
                )
            );
            t_3.assign(t);
        }
    }
}

pub static LANGUAGE_SERVER_GOTO_TYPE_DEFINITION_NO_DATA_FOR_FILE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_language_server_goto_type_definition_no_data_for_file_test_test_info() {
    *LANGUAGE_SERVER_GOTO_TYPE_DEFINITION_NO_DATA_FOR_FILE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LanguageServer".p(), rt::zeroed!(allocator<i8>))).0), c"GotoTypeDefinitionNoDataForFile".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/ls-server-data-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 82)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/ls-server-data-unittest.cc".p(), 82), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/ls-server-data-unittest.cc".p(), 82), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLanguageServerGotoTypeDefinitionNoDataForFileTest>(TestFactoryImpl::<LanguageServerGotoTypeDefinitionNoDataForFileTest>::new_language_server_goto_type_definition_no_data_for_file_test())).0).release().cast())
    };
}

impl LanguageServerGotoTypeDefinitionNoDataForFileTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(LANGUAGE_SERVER_GOTO_TYPE_DEFINITION_NO_DATA_FOR_FILE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: LanguageServerGotoTypeDefinitionNoDataForFileTestVtable {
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

// TODO(almuthanna): This test was skipped because it causes a crash when it is
// ran on Fuchsia. This issue should be solved later on
// Ticket: https://crbug.com/1028617

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerGotoLabelDefinitionInSignatureTest {
    pub base: Test,
}

rt::derives!(LanguageServerGotoLabelDefinitionInSignatureTest, base: Test);

impl LanguageServerGotoLabelDefinitionInSignatureTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(string, source = string::with_value(c"type void;\ntype never;\nmacro Foo(): never labels Fail {\n  goto Fail;\n}\nmacro Bar(): void labels Bailout {\n  Foo() otherwise Bailout;\n}\n".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(compiler = TestCompiler::construct());
        compiler.compile(source.p());
        // Find the definition for 'Bailout' of the otherwise clause on line 6.
        let id = SourceFileMap::get_source_id(Ptr::to(
            &mut rt::scoped(string::with_value(c"dummy-filename.tq".p(), rt::zeroed!(allocator<i8>))).0,
        ));
        let maybe_position = LanguageServerData::find_definition(id, LineAndColumn::with_unknown_offset(6, 18));
        assert_true!(
            maybe_position.base.has_value_2(),
            c"../../test/unittests/torque/ls-server-data-unittest.cc",
            c"maybe_position.has_value()",
            114
        );
        expect_eq_2!(
            maybe_position.deref_mut(),
            Ptr::to(&mut SourcePosition {
                source: id,
                start: LineAndColumn::with_unknown_offset(5, 25),
                end: LineAndColumn::with_unknown_offset(5, 32)
            }),
            SourcePosition,
            SourcePosition,
            c"*maybe_position",
            c"(SourcePosition{id, LineAndColumn::WithUnknownOffset(5, 25), LineAndColumn::WithUnknownOffset(5, 32)})",
            c"../../test/unittests/torque/ls-server-data-unittest.cc",
            117
        );
    }
}

pub static LANGUAGE_SERVER_GOTO_LABEL_DEFINITION_IN_SIGNATURE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_language_server_goto_label_definition_in_signature_test_test_info() {
    *LANGUAGE_SERVER_GOTO_LABEL_DEFINITION_IN_SIGNATURE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LanguageServer".p(), rt::zeroed!(allocator<i8>))).0), c"GotoLabelDefinitionInSignature".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/ls-server-data-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 96)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/ls-server-data-unittest.cc".p(), 96), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/ls-server-data-unittest.cc".p(), 96), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLanguageServerGotoLabelDefinitionInSignatureTest>(TestFactoryImpl::<LanguageServerGotoLabelDefinitionInSignatureTest>::new_language_server_goto_label_definition_in_signature_test())).0).release().cast())
    };
}

impl LanguageServerGotoLabelDefinitionInSignatureTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(LANGUAGE_SERVER_GOTO_LABEL_DEFINITION_IN_SIGNATURE_TEST_VTABLE));
        // TODO(almuthanna): This test was skipped because it causes a crash when it is
        // ran on Fuchsia. This issue should be solved later on
        // Ticket: https://crbug.com/1028617
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: LanguageServerGotoLabelDefinitionInSignatureTestVtable {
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
pub struct LanguageServerGotoLabelDefinitionInTryBlockTest {
    pub base: Test,
}

rt::derives!(LanguageServerGotoLabelDefinitionInTryBlockTest, base: Test);

impl LanguageServerGotoLabelDefinitionInTryBlockTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(string, source = string::with_value(c"type void;\ntype never;\nmacro Foo(): never labels Fail {\n  goto Fail;\n}\nmacro Bar(): void {\n  try { Foo() otherwise Bailout; }\n  label Bailout {}\n}\n".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(compiler = TestCompiler::construct());
        compiler.compile(source.p());
        // Find the definition for 'Bailout' of the otherwise clause on line 6.
        let id = SourceFileMap::get_source_id(Ptr::to(
            &mut rt::scoped(string::with_value(c"dummy-filename.tq".p(), rt::zeroed!(allocator<i8>))).0,
        ));
        let maybe_position = LanguageServerData::find_definition(id, LineAndColumn::with_unknown_offset(6, 25));
        assert_true!(
            maybe_position.base.has_value_2(),
            c"../../test/unittests/torque/ls-server-data-unittest.cc",
            c"maybe_position.has_value()",
            140
        );
        expect_eq_2!(
            maybe_position.deref_mut(),
            Ptr::to(&mut SourcePosition {
                source: id,
                start: LineAndColumn::with_unknown_offset(7, 8),
                end: LineAndColumn::with_unknown_offset(7, 15)
            }),
            SourcePosition,
            SourcePosition,
            c"*maybe_position",
            c"(SourcePosition{id, LineAndColumn::WithUnknownOffset(7, 8), LineAndColumn::WithUnknownOffset(7, 15)})",
            c"../../test/unittests/torque/ls-server-data-unittest.cc",
            143
        );
    }
}

pub static LANGUAGE_SERVER_GOTO_LABEL_DEFINITION_IN_TRY_BLOCK_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_language_server_goto_label_definition_in_try_block_test_test_info() {
    *LANGUAGE_SERVER_GOTO_LABEL_DEFINITION_IN_TRY_BLOCK_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LanguageServer".p(), rt::zeroed!(allocator<i8>))).0), c"GotoLabelDefinitionInTryBlock".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/ls-server-data-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 121)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/ls-server-data-unittest.cc".p(), 121), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/ls-server-data-unittest.cc".p(), 121), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLanguageServerGotoLabelDefinitionInTryBlockTest>(TestFactoryImpl::<LanguageServerGotoLabelDefinitionInTryBlockTest>::new_language_server_goto_label_definition_in_try_block_test())).0).release().cast())
    };
}

impl LanguageServerGotoLabelDefinitionInTryBlockTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(LANGUAGE_SERVER_GOTO_LABEL_DEFINITION_IN_TRY_BLOCK_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: LanguageServerGotoLabelDefinitionInTryBlockTestVtable {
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

// TODO(almuthanna): This test was skipped because it causes a crash when it is
// ran on Fuchsia. This issue should be solved later on
// Ticket: https://crbug.com/1028617

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerGotoDefinitionClassSuperTypeTest {
    pub base: Test,
}

rt::derives!(LanguageServerGotoDefinitionClassSuperTypeTest, base: Test);

impl LanguageServerGotoDefinitionClassSuperTypeTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(string, source = string::with_value(c"type void;\ntype never;\ntype Tagged generates 'TNode<Object>' constexpr 'ObjectPtr';\nextern class HeapObject extends Tagged {}".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(compiler = TestCompiler::construct());
        compiler.compile(source.p());
        // Find the definition for 'Tagged' of the 'extends' on line 3.
        let id = SourceFileMap::get_source_id(Ptr::to(
            &mut rt::scoped(string::with_value(c"dummy-filename.tq".p(), rt::zeroed!(allocator<i8>))).0,
        ));
        let maybe_position = LanguageServerData::find_definition(id, LineAndColumn::with_unknown_offset(3, 33));
        assert_true!(
            maybe_position.base.has_value_2(),
            c"../../test/unittests/torque/ls-server-data-unittest.cc",
            c"maybe_position.has_value()",
            164
        );
        expect_eq_2!(
            maybe_position.deref_mut(),
            Ptr::to(&mut SourcePosition {
                source: id,
                start: LineAndColumn::with_unknown_offset(2, 5),
                end: LineAndColumn::with_unknown_offset(2, 11)
            }),
            SourcePosition,
            SourcePosition,
            c"*maybe_position",
            c"(SourcePosition{id, LineAndColumn::WithUnknownOffset(2, 5), LineAndColumn::WithUnknownOffset(2, 11)})",
            c"../../test/unittests/torque/ls-server-data-unittest.cc",
            167
        );
    }
}

pub static LANGUAGE_SERVER_GOTO_DEFINITION_CLASS_SUPER_TYPE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_language_server_goto_definition_class_super_type_test_test_info() {
    *LANGUAGE_SERVER_GOTO_DEFINITION_CLASS_SUPER_TYPE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LanguageServer".p(), rt::zeroed!(allocator<i8>))).0), c"GotoDefinitionClassSuperType".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/ls-server-data-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 150)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/ls-server-data-unittest.cc".p(), 150), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/ls-server-data-unittest.cc".p(), 150), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLanguageServerGotoDefinitionClassSuperTypeTest>(TestFactoryImpl::<LanguageServerGotoDefinitionClassSuperTypeTest>::new_language_server_goto_definition_class_super_type_test())).0).release().cast())
    };
}

impl LanguageServerGotoDefinitionClassSuperTypeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(LANGUAGE_SERVER_GOTO_DEFINITION_CLASS_SUPER_TYPE_TEST_VTABLE));
        // TODO(almuthanna): This test was skipped because it causes a crash when it is
        // ran on Fuchsia. This issue should be solved later on
        // Ticket: https://crbug.com/1028617
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: LanguageServerGotoDefinitionClassSuperTypeTestVtable {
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
pub struct LanguageServerGotoLabelDefinitionInSignatureGotoStmtTest {
    pub base: Test,
}

rt::derives!(LanguageServerGotoLabelDefinitionInSignatureGotoStmtTest, base: Test);

impl LanguageServerGotoLabelDefinitionInSignatureGotoStmtTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            string,
            source = string::with_value(
                c"type void;\ntype never;\nmacro Foo(): never labels Fail {\n  goto Fail;\n}\n".p(),
                rt::zeroed!(allocator<i8>)
            )
        );
        rt::object!(compiler = TestCompiler::construct());
        compiler.compile(source.p());
        // Find the definition for 'Fail' of the goto statement on line 3.
        let id = SourceFileMap::get_source_id(Ptr::to(
            &mut rt::scoped(string::with_value(c"dummy-filename.tq".p(), rt::zeroed!(allocator<i8>))).0,
        ));
        let maybe_position = LanguageServerData::find_definition(id, LineAndColumn::with_unknown_offset(3, 7));
        assert_true!(
            maybe_position.base.has_value_2(),
            c"../../test/unittests/torque/ls-server-data-unittest.cc",
            c"maybe_position.has_value()",
            186
        );
        expect_eq_2!(
            maybe_position.deref_mut(),
            Ptr::to(&mut SourcePosition {
                source: id,
                start: LineAndColumn::with_unknown_offset(2, 26),
                end: LineAndColumn::with_unknown_offset(2, 30)
            }),
            SourcePosition,
            SourcePosition,
            c"*maybe_position",
            c"(SourcePosition{id, LineAndColumn::WithUnknownOffset(2, 26), LineAndColumn::WithUnknownOffset(2, 30)})",
            c"../../test/unittests/torque/ls-server-data-unittest.cc",
            189
        );
    }
}

pub static LANGUAGE_SERVER_GOTO_LABEL_DEFINITION_IN_SIGNATURE_GOTO_STMT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_language_server_goto_label_definition_in_signature_goto_stmt_test_test_info() {
    *LANGUAGE_SERVER_GOTO_LABEL_DEFINITION_IN_SIGNATURE_GOTO_STMT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LanguageServer".p(), rt::zeroed!(allocator<i8>))).0), c"GotoLabelDefinitionInSignatureGotoStmt".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/ls-server-data-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 171)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/ls-server-data-unittest.cc".p(), 171), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/ls-server-data-unittest.cc".p(), 171), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLanguageServerGotoLabelDefinitionInSignatureGotoStmtTest>(TestFactoryImpl::<LanguageServerGotoLabelDefinitionInSignatureGotoStmtTest>::new_language_server_goto_label_definition_in_signature_goto_stmt_test())).0).release().cast())
    };
}

impl LanguageServerGotoLabelDefinitionInSignatureGotoStmtTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(LANGUAGE_SERVER_GOTO_LABEL_DEFINITION_IN_SIGNATURE_GOTO_STMT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: LanguageServerGotoLabelDefinitionInSignatureGotoStmtTestVtable {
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
pub struct LanguageServerGotoLabelDefinitionInTryBlockGotoTest {
    pub base: Test,
}

rt::derives!(LanguageServerGotoLabelDefinitionInTryBlockGotoTest, base: Test);

impl LanguageServerGotoLabelDefinitionInTryBlockGotoTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            string,
            source = string::with_value(
                c"type void;\ntype never;\nmacro Bar(): void {\n  try { goto Bailout; }\n  label Bailout {}\n}\n".p(),
                rt::zeroed!(allocator<i8>)
            )
        );
        rt::object!(compiler = TestCompiler::construct());
        compiler.compile(source.p());
        // Find the definition for 'Bailout' of the goto statement on line 3.
        let id = SourceFileMap::get_source_id(Ptr::to(
            &mut rt::scoped(string::with_value(c"dummy-filename.tq".p(), rt::zeroed!(allocator<i8>))).0,
        ));
        let maybe_position = LanguageServerData::find_definition(id, LineAndColumn::with_unknown_offset(3, 13));
        assert_true!(
            maybe_position.base.has_value_2(),
            c"../../test/unittests/torque/ls-server-data-unittest.cc",
            c"maybe_position.has_value()",
            208
        );
        expect_eq_2!(
            maybe_position.deref_mut(),
            Ptr::to(&mut SourcePosition {
                source: id,
                start: LineAndColumn::with_unknown_offset(4, 8),
                end: LineAndColumn::with_unknown_offset(4, 15)
            }),
            SourcePosition,
            SourcePosition,
            c"*maybe_position",
            c"(SourcePosition{id, LineAndColumn::WithUnknownOffset(4, 8), LineAndColumn::WithUnknownOffset(4, 15)})",
            c"../../test/unittests/torque/ls-server-data-unittest.cc",
            211
        );
    }
}

pub static LANGUAGE_SERVER_GOTO_LABEL_DEFINITION_IN_TRY_BLOCK_GOTO_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_language_server_goto_label_definition_in_try_block_goto_test_test_info() {
    *LANGUAGE_SERVER_GOTO_LABEL_DEFINITION_IN_TRY_BLOCK_GOTO_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LanguageServer".p(), rt::zeroed!(allocator<i8>))).0), c"GotoLabelDefinitionInTryBlockGoto".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/ls-server-data-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 192)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/ls-server-data-unittest.cc".p(), 192), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/ls-server-data-unittest.cc".p(), 192), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLanguageServerGotoLabelDefinitionInTryBlockGotoTest>(TestFactoryImpl::<LanguageServerGotoLabelDefinitionInTryBlockGotoTest>::new_language_server_goto_label_definition_in_try_block_goto_test())).0).release().cast())
    };
}

impl LanguageServerGotoLabelDefinitionInTryBlockGotoTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(LANGUAGE_SERVER_GOTO_LABEL_DEFINITION_IN_TRY_BLOCK_GOTO_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: LanguageServerGotoLabelDefinitionInTryBlockGotoTestVtable {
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
pub struct LanguageServerGotoLabelDefinitionGotoInOtherwiseTest {
    pub base: Test,
}

rt::derives!(LanguageServerGotoLabelDefinitionGotoInOtherwiseTest, base: Test);

impl LanguageServerGotoLabelDefinitionGotoInOtherwiseTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(string, source = string::with_value(c"type void;\ntype never;\nmacro Foo(): never labels Fail {\n  goto Fail;\n}\nmacro Bar(): void {\n  try { Foo() otherwise goto Bailout; }\n  label Bailout {}\n}\n".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(compiler = TestCompiler::construct());
        compiler.compile(source.p());
        // Find the definition for 'Bailout' of the otherwise clause on line 6.
        let id = SourceFileMap::get_source_id(Ptr::to(
            &mut rt::scoped(string::with_value(c"dummy-filename.tq".p(), rt::zeroed!(allocator<i8>))).0,
        ));
        let maybe_position = LanguageServerData::find_definition(id, LineAndColumn::with_unknown_offset(6, 30));
        assert_true!(
            maybe_position.base.has_value_2(),
            c"../../test/unittests/torque/ls-server-data-unittest.cc",
            c"maybe_position.has_value()",
            233
        );
        expect_eq_2!(
            maybe_position.deref_mut(),
            Ptr::to(&mut SourcePosition {
                source: id,
                start: LineAndColumn::with_unknown_offset(7, 8),
                end: LineAndColumn::with_unknown_offset(7, 15)
            }),
            SourcePosition,
            SourcePosition,
            c"*maybe_position",
            c"(SourcePosition{id, LineAndColumn::WithUnknownOffset(7, 8), LineAndColumn::WithUnknownOffset(7, 15)})",
            c"../../test/unittests/torque/ls-server-data-unittest.cc",
            236
        );
    }
}

pub static LANGUAGE_SERVER_GOTO_LABEL_DEFINITION_GOTO_IN_OTHERWISE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_language_server_goto_label_definition_goto_in_otherwise_test_test_info() {
    *LANGUAGE_SERVER_GOTO_LABEL_DEFINITION_GOTO_IN_OTHERWISE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LanguageServer".p(), rt::zeroed!(allocator<i8>))).0), c"GotoLabelDefinitionGotoInOtherwise".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/ls-server-data-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 214)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/ls-server-data-unittest.cc".p(), 214), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/ls-server-data-unittest.cc".p(), 214), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLanguageServerGotoLabelDefinitionGotoInOtherwiseTest>(TestFactoryImpl::<LanguageServerGotoLabelDefinitionGotoInOtherwiseTest>::new_language_server_goto_label_definition_goto_in_otherwise_test())).0).release().cast())
    };
}

impl LanguageServerGotoLabelDefinitionGotoInOtherwiseTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(LANGUAGE_SERVER_GOTO_LABEL_DEFINITION_GOTO_IN_OTHERWISE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: LanguageServerGotoLabelDefinitionGotoInOtherwiseTestVtable {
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
pub struct LanguageServerSymbolsArePopulatedTest {
    pub base: Test,
}

rt::derives!(LanguageServerSymbolsArePopulatedTest, base: Test);

impl LanguageServerSymbolsArePopulatedTest {
    pub unsafe fn test_body(&self) {
        // Small test to ensure that the GlobalContext is correctly set in
        // the LanguageServerData class and declarables are sorted into the
        // SymbolsMap.
        rt::scoped!(string, source = string::with_value(c"\n      type void;\n      type never;\n\n      macro Foo(): never labels Fail {\n        goto Fail;\n      }\n  ".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(compiler = TestCompiler::construct());
        compiler.compile(source.p());
        let id = SourceFileMap::get_source_id(Ptr::to(
            &mut rt::scoped(string::with_value(c"dummy-filename.tq".p(), rt::zeroed!(allocator<i8>))).0,
        ));
        let symbols = LanguageServerData::symbols_for_source_id(id);
        assert_false_2!(
            symbols.empty(),
            c"../../test/unittests/torque/ls-server-data-unittest.cc",
            c"symbols.empty()",
            257
        );
    }
}

pub static LANGUAGE_SERVER_SYMBOLS_ARE_POPULATED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_language_server_symbols_are_populated_test_test_info() {
    *LANGUAGE_SERVER_SYMBOLS_ARE_POPULATED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LanguageServer".p(), rt::zeroed!(allocator<i8>))).0), c"SymbolsArePopulated".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/ls-server-data-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 239)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/ls-server-data-unittest.cc".p(), 239), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/ls-server-data-unittest.cc".p(), 239), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLanguageServerSymbolsArePopulatedTest>(TestFactoryImpl::<LanguageServerSymbolsArePopulatedTest>::new_language_server_symbols_are_populated_test())).0).release().cast())
    };
}

impl LanguageServerSymbolsArePopulatedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(LANGUAGE_SERVER_SYMBOLS_ARE_POPULATED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: LanguageServerSymbolsArePopulatedTestVtable {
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
