// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/regress/regress-568831099-unittest.cc

use std::ptr;
use crate::include::v8_local_handle::{HandleScope, Local};
use crate::lib::memory::{UniquePtrRegress568831099TestReparseFunctionConstructorToplevelTest, allocator, make_unique};
use crate::lib::string::string;
use crate::src::api::api::Utils;
use crate::src::base::strong_alias::CreateSourcePositions;
use crate::src::common::globals::{FUNCTION_LITERAL_ID_TOP_LEVEL, ParseRestriction};
use crate::src::handles::handles::{DirectHandle, Handle_2};
use crate::src::objects::casting::cast;
use crate::src::objects::function_syntax_kind::FunctionSyntaxKind;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::objects::Object;
use crate::src::objects::script::{CompilationKind, Script};
use crate::src::objects::shared_function_info::{IsCompiledScope, SharedFunctionInfo};
use crate::src::objects::tagged::Tagged;
use crate::src::parsing::parse_info::UnoptimizedCompileFlags;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_context;
use crate::test_::unittests::test_utils::{TestWithContext, TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, assert_false, assert_true, expect_eq, expect_eq_2, expect_true,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Regress568831099TestReparseFunctionConstructorToplevelTest {
    pub base: TestWithContext,
}

rt::derives!(Regress568831099TestReparseFunctionConstructorToplevelTest, base: TestWithContext);

impl Regress568831099TestReparseFunctionConstructorToplevelTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        TestWithIsolate::run_js(self, c"var anonymous = 40;\nvar fn = new Function('a', 'if (a === 0) { anonymous; a.x } a.s = 1; return a.s + anonymous;');\nfor (var i = 0; i < 20; i++) fn({s: 0});\n".p());
        let global = self.context().global();
        let fn_ = cast::<JSFunction, Object, _, DirectHandle<JSFunction>>(Utils::open_direct_handle_data(
            Ptr::to(&mut global.get(self.context(), Local::from_local(TestWithIsolate::new_string(self, c"fn".p()))))
                .to_local_checked()
                .deref()
                .cast(),
        ));
        let inner_sfi = Handle_2::with_object(fn_.shared(), TestWithIsolate::i_isolate(self));
        let script = <DirectHandle<Script>>::with_object(
            cast::<Script, HeapObject, _, Tagged<Script>>(inner_sfi.script()),
            TestWithIsolate::i_isolate(self),
        );
        expect_eq!(
            Ptr::to(&mut script.compilation_kind()),
            Ptr::to(&mut CompilationKind::FunctionConstructor),
            CompilationKind,
            CompilationKind,
            c"script->compilation_kind()",
            c"Script::CompilationKind::kFunctionConstructor",
            c"../../test/unittests/regress/regress-568831099-unittest.cc",
            37
        );
        expect_eq!(
            Ptr::to(&mut inner_sfi.syntax_kind()),
            Ptr::to(&mut FunctionSyntaxKind::AnonymousExpression),
            FunctionSyntaxKind,
            FunctionSyntaxKind,
            c"inner_sfi->syntax_kind()",
            c"FunctionSyntaxKind::kAnonymousExpression",
            c"../../test/unittests/regress/regress-568831099-unittest.cc",
            38
        );
        let expected_slot_count = inner_sfi.feedback_metadata().slot_count();
        assert_true!(
            fn_.has_feedback_vector(),
            c"../../test/unittests/regress/regress-568831099-unittest.cc",
            c"fn->has_feedback_vector()",
            41
        );
        expect_eq!(
            Ptr::to(&mut (*Ptr::to(&mut fn_.feedback_vector().length()).value_move() as i32)),
            expected_slot_count.p(),
            i32,
            i32,
            c"static_cast<int>(fn->feedback_vector()->length().value())",
            c"expected_slot_count",
            c"../../test/unittests/regress/regress-568831099-unittest.cc",
            43
        );
        let maybe_toplevel = script.infos().get(FUNCTION_LITERAL_ID_TOP_LEVEL as u32);
        let toplevel_sfi = Handle_2::with_object(
            cast::<SharedFunctionInfo, HeapObject, _, Tagged<SharedFunctionInfo>>(
                maybe_toplevel.get_heap_object_assume_weak_weak(),
            ),
            TestWithIsolate::i_isolate(self),
        );
        assert_true!(
            toplevel_sfi.is_toplevel(),
            c"../../test/unittests/regress/regress-568831099-unittest.cc",
            c"toplevel_sfi->is_toplevel()",
            50
        );
        // Top-level compiles for FunctionConstructor scripts must restore the
        // ONLY_SINGLE_FUNCTION_LITERAL parse restriction, while inner function
        // compiles must not.
        let toplevel_flags =
            UnoptimizedCompileFlags::for_function_compile(TestWithIsolate::i_isolate(self), toplevel_sfi.deref());
        expect_eq!(
            Ptr::to(&mut toplevel_flags.parse_restriction()),
            Ptr::to(&mut ParseRestriction::ONLY_SINGLE_FUNCTION_LITERAL),
            ParseRestriction,
            ParseRestriction,
            c"toplevel_flags.parse_restriction()",
            c"ONLY_SINGLE_FUNCTION_LITERAL",
            c"../../test/unittests/regress/regress-568831099-unittest.cc",
            57
        );
        let inner_flags =
            UnoptimizedCompileFlags::for_function_compile(TestWithIsolate::i_isolate(self), inner_sfi.deref());
        expect_eq!(
            Ptr::to(&mut inner_flags.parse_restriction()),
            Ptr::to(&mut ParseRestriction::NO_PARSE_RESTRICTION),
            ParseRestriction,
            ParseRestriction,
            c"inner_flags.parse_restriction()",
            c"NO_PARSE_RESTRICTION",
            c"../../test/unittests/regress/regress-568831099-unittest.cc",
            61
        );
        // Exercise source position collection on the top-level SFI while compiled.
        SharedFunctionInfo::ensure_source_positions_available(
            TestWithIsolate::i_isolate(self),
            DirectHandle::from_handle(toplevel_sfi),
        );
        // Flush bytecode from both the top-level SFI and the inner function SFI,
        // while `fn` keeps its FeedbackVector.
        if toplevel_sfi.can_discard_compiled(Ptr::null()) {
            SharedFunctionInfo::discard_compiled(
                TestWithIsolate::i_isolate(self),
                DirectHandle::from_handle(toplevel_sfi),
            );
        }
        assert_true!(
            inner_sfi.can_discard_compiled(Ptr::null()),
            c"../../test/unittests/regress/regress-568831099-unittest.cc",
            c"inner_sfi->CanDiscardCompiled()",
            71
        );
        SharedFunctionInfo::discard_compiled(TestWithIsolate::i_isolate(self), DirectHandle::from_handle(inner_sfi));
        assert_false!(
            toplevel_sfi.is_compiled(),
            c"../../test/unittests/regress/regress-568831099-unittest.cc",
            c"toplevel_sfi->is_compiled()",
            73
        );
        assert_false!(
            inner_sfi.is_compiled(),
            c"../../test/unittests/regress/regress-568831099-unittest.cc",
            c"inner_sfi->is_compiled()",
            74
        );
        // Recompiling the top-level SFI also eagerly recompiles the parenthesized
        // `(function anonymous(...) { ... })` inner SFI. It must still be parsed as
        // an anonymous dynamic function declaration rather than a named function
        // expression.
        let mut is_compiled_scope = IsCompiledScope::new();
        SharedFunctionInfo::ensure_bytecode_array_available(
            TestWithIsolate::i_isolate(self),
            toplevel_sfi,
            is_compiled_scope.p(),
            CreateSourcePositions::new(true),
        );
        expect_true!(
            toplevel_sfi.is_compiled(),
            c"../../test/unittests/regress/regress-568831099-unittest.cc",
            c"toplevel_sfi->is_compiled()",
            84
        );
        expect_true!(
            inner_sfi.is_compiled(),
            c"../../test/unittests/regress/regress-568831099-unittest.cc",
            c"inner_sfi->is_compiled()",
            85
        );
        expect_eq!(
            Ptr::to(&mut inner_sfi.syntax_kind()),
            Ptr::to(&mut FunctionSyntaxKind::AnonymousExpression),
            FunctionSyntaxKind,
            FunctionSyntaxKind,
            c"inner_sfi->syntax_kind()",
            c"FunctionSyntaxKind::kAnonymousExpression",
            c"../../test/unittests/regress/regress-568831099-unittest.cc",
            86
        );
        expect_eq!(
            Ptr::to(&mut inner_sfi.feedback_metadata().slot_count()),
            expected_slot_count.p(),
            i32,
            i32,
            c"inner_sfi->feedback_metadata()->slot_count()",
            c"expected_slot_count",
            c"../../test/unittests/regress/regress-568831099-unittest.cc",
            87
        );
        let result = TestWithIsolate::run_js(self, c"fn({s: 0})".p());
        expect_eq_2!(
            Ptr::to(&mut Ptr::to(&mut result.int32_value(self.context())).from_just_move()),
            Ptr::to(&mut 41),
            i32,
            i32,
            c"result->Int32Value(context()).FromJust()",
            c"41",
            c"../../test/unittests/regress/regress-568831099-unittest.cc",
            90
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"Regress568831099Test".p(), rt::zeroed!(allocator<i8>))).0), c"ReparseFunctionConstructorToplevel".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/regress/regress-568831099-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 21)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/regress/regress-568831099-unittest.cc".p(), 21), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/regress/regress-568831099-unittest.cc".p(), 21), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRegress568831099TestReparseFunctionConstructorToplevelTest>(TestFactoryImpl::<Regress568831099TestReparseFunctionConstructorToplevelTest>::new_regress568831099_test_reparse_function_constructor_toplevel_test())).0).release().cast())
    };
}

impl Regress568831099TestReparseFunctionConstructorToplevelTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REGRESS568831099_TEST_REPARSE_FUNCTION_CONSTRUCTOR_TOPLEVEL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Regress568831099TestReparseFunctionConstructorToplevelTestVtable {
    pub destroy: unsafe fn(*mut Regress568831099TestReparseFunctionConstructorToplevelTest),
    pub delete: unsafe fn(*mut Regress568831099TestReparseFunctionConstructorToplevelTest),
    pub set_up: unsafe fn(*mut Regress568831099TestReparseFunctionConstructorToplevelTest),
    pub tear_down: unsafe fn(*mut Regress568831099TestReparseFunctionConstructorToplevelTest),
    pub test_body: unsafe fn(*mut Regress568831099TestReparseFunctionConstructorToplevelTest),
    pub setup: unsafe fn(
        *mut Regress568831099TestReparseFunctionConstructorToplevelTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REGRESS568831099_TEST_REPARSE_FUNCTION_CONSTRUCTOR_TOPLEVEL_TEST_VTABLE: rt::Const<(
    rt::VTable<Regress568831099TestReparseFunctionConstructorToplevelTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: Regress568831099TestReparseFunctionConstructorToplevelTestVtable {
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
