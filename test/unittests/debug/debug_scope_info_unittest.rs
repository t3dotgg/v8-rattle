// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/debug/debug-scope-info-unittest.cc

use std::ptr;
use crate::include::v8_local_handle;
use crate::include::v8_callbacks::NO_GC_CALLBACK_FLAGS;
use crate::include::v8_local_handle::Local;
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_object::Object;
use crate::include::v8_script::{NoCacheReason, ScriptCompiler, ScriptCompilerSource};
use crate::lib::iterator::distance_2;
use crate::lib::memory::{
    UniquePtrDebugScopeInfoTestArgumentsAllocationInfoTest,
    UniquePtrDebugScopeInfoTestArgumentsWithLargeContextIndexTest,
    UniquePtrDebugScopeInfoTestArrowAndNormalFunctionScopeTest,
    UniquePtrDebugScopeInfoTestClassStaticBlockIsDeclarationScopeTest,
    UniquePtrDebugScopeInfoTestComplexScopeTypesTest,
    UniquePtrDebugScopeInfoTestContainsPositionClassScopeIncludesStartTest,
    UniquePtrDebugScopeInfoTestContainsPositionTest,
    UniquePtrDebugScopeInfoTestContainsPositionWithScopeIncludesStartTest,
    UniquePtrDebugScopeInfoTestContextSlotIndexAboveUint16MaxTest,
    UniquePtrDebugScopeInfoTestDebugScriptScopeInfoSideTableTest, UniquePtrDebugScopeInfoTestDeeplyNestedScopesTest,
    UniquePtrDebugScopeInfoTestEmptyScriptTest,
    UniquePtrDebugScopeInfoTestEnsureDebugScriptScopeInfoCacheMissDefaultArgsTest,
    UniquePtrDebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalPostGCTest,
    UniquePtrDebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalSloppyCallerSloppyEvalTest,
    UniquePtrDebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalSloppyCallerStrictEvalTest,
    UniquePtrDebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalStrictCallerNoContextTest,
    UniquePtrDebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalStrictFunctionNoContextTest,
    UniquePtrDebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalTest,
    UniquePtrDebugScopeInfoTestEnsureDebugScriptScopeInfoFunctionConstructorTest,
    UniquePtrDebugScopeInfoTestEnsureDebugScriptScopeInfoIndirectEvalStrictBodyTest,
    UniquePtrDebugScopeInfoTestEnsureDebugScriptScopeInfoIndirectEvalTest,
    UniquePtrDebugScopeInfoTestEnsureDebugScriptScopeInfoModuleTest,
    UniquePtrDebugScopeInfoTestEnsureDebugScriptScopeInfoTest,
    UniquePtrDebugScopeInfoTestEnsureDebugScriptScopeInfoWrappedScriptContextExtensionTest,
    UniquePtrDebugScopeInfoTestEnsureDebugScriptScopeInfoWrappedScriptStrictModeTest,
    UniquePtrDebugScopeInfoTestEnsureDebugScriptScopeInfoWrappedScriptTest,
    UniquePtrDebugScopeInfoTestFindClosureScopeDistinguishesScopeTypesTest,
    UniquePtrDebugScopeInfoTestFindClosureScopeForFunctionTest,
    UniquePtrDebugScopeInfoTestFindClosureScopeForModuleScopeTest,
    UniquePtrDebugScopeInfoTestFindClosureScopeForScriptScopeTest,
    UniquePtrDebugScopeInfoTestFindClosureScopeMatchesSerializationOrderTest,
    UniquePtrDebugScopeInfoTestFindClosureScopeNestedArrowFunctionsTest,
    UniquePtrDebugScopeInfoTestFindClosureScopeNoMatchTest,
    UniquePtrDebugScopeInfoTestFindEvalOuterScopeChainedDirectEvalTest,
    UniquePtrDebugScopeInfoTestFindEvalOuterScopeNestedBlocksTest,
    UniquePtrDebugScopeInfoTestFindEvalOuterScopeNonDirectEvalTest,
    UniquePtrDebugScopeInfoTestFindEvalOuterScopeTopLevelScriptTest,
    UniquePtrDebugScopeInfoTestFindInnermostScopeCatchScopeTest,
    UniquePtrDebugScopeInfoTestFindInnermostScopeClassComputedFieldKeyTest,
    UniquePtrDebugScopeInfoTestFindInnermostScopeClassScopeTest,
    UniquePtrDebugScopeInfoTestFindInnermostScopeNestedBlocksTest,
    UniquePtrDebugScopeInfoTestFindInnermostScopeOutsideOfClosureScopeTest,
    UniquePtrDebugScopeInfoTestFindInnermostScopeSkipsFunctionScopesTest,
    UniquePtrDebugScopeInfoTestFindInnermostScopeStartsAtClosureScopeTest,
    UniquePtrDebugScopeInfoTestFindInnermostScopeSwitchStatementTest,
    UniquePtrDebugScopeInfoTestFindInnermostScopeWithScopeTest, UniquePtrDebugScopeInfoTestFunctionVariableInfoTest,
    UniquePtrDebugScopeInfoTestFunctionVariableWithLargeContextIndexTest,
    UniquePtrDebugScopeInfoTestMultipleFunctionsAndSiblingsTest,
    UniquePtrDebugScopeInfoTestNeedsContextAndUniqueIdTest, UniquePtrDebugScopeInfoTestNestedBlockScopesTest,
    UniquePtrDebugScopeInfoTestNestedFunctionScopesTest, UniquePtrDebugScopeInfoTestReceiverAllocationInfoTest,
    UniquePtrDebugScopeInfoTestScopeVariablesTest, UniquePtrDebugScopeInfoTestScopeWithVeryManyVariablesTest,
    UniquePtrDebugScopeInfoTestSideTableClearedOnUnloadTest, UniquePtrDebugScopeInfoTestSingleScriptScopeTest,
    UniquePtrDebugScopeInfoTestStrictAndNonSimpleParamsTest,
    UniquePtrDebugScopeInfoTestSyntheticAndReceiverVariablesTest,
    UniquePtrDebugScopeInfoTestVarblockScopeIsDeclarationScopeTest,
    UniquePtrDebugScopeInfoTestVarblockScopeWithSloppyEvalTest,
    UniquePtrDebugScopeInfoTestVariableWithLargeParameterSlotIndexTest, allocator, default_delete, make_unique,
    unique_ptr,
};
use crate::lib::optional::{NULLOPT, optional_3};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::utility::pair;
use crate::lib::vector::vector;
use crate::src::api::api::Utils;
use crate::src::ast::scopes::{DeclarationScope, Scope};
use crate::src::base::flags::GCFlags;
use crate::src::base::logging::{check, check_ne};
use crate::src::base::numerics::safe_conversions::checked_cast_i32_isize;
use crate::src::base::strong_alias::{PerformHeapLimitCheck, ReportStatisticsMode};
use crate::src::common::globals::{
    AllocationType, GarbageCollectionReason, InitializationFlag, LanguageMode, ScopeType, ScriptEventType,
    VariableAllocationInfo, VariableLocation, VariableMode,
};
use crate::src::debug::debug_interface::{DebugDelegate, ExceptionType, set_debug_delegate};
use crate::src::debug::debug_scope_info::{
    DebugScriptScope, debug_script_scope_count, ensure_debug_script_scope_info, find_closure_scope_i32,
    find_eval_outer_scope, find_innermost_scope, serialize_debug_script_scope_info,
};
use crate::src::debug::interface_types::Location;
use crate::src::handles::handles::{DirectHandle, DirectHandleString, HandleScope, Handle_2};
use crate::src::heap::heap::GCFlag;
use crate::src::objects::casting::cast;
use crate::src::objects::contexts::Context;
use crate::src::objects::debug_objects::DebugScriptScopeInfo;
use crate::src::objects::heap_object::{HeapObject, is_fixed_array_heap_object, is_native_context_heap_object};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::script::{CompilationKind, Script};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::string::{EqualityType, InternalizedString};
use crate::src::objects::tagged::Tagged;
use crate::src::parsing::parse_info::{
    ParseInfo, ReusableUnoptimizedCompileState, UnoptimizedCompileFlags, UnoptimizedCompileState,
};
use crate::src::parsing::parsing::parse_program;
use crate::test_::unittests::copies::lib::memory::{make_unique_parse_info, make_unique_reusable_unoptimized_compile_state};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ne_i32;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_debug_scope_info_test;
use crate::test_::unittests::test_utils::{
    CountersMode, TestWithContext, TestWithIsolate, TestWithNativeContext, TestWithPlatform, WithIsolateMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, assert_eq, assert_false, assert_true, expect_eq,
    expect_eq_2, expect_eq_3, expect_false, expect_false_2, expect_ge_2, expect_ge_4, expect_gt, expect_le_3,
    expect_le_4, expect_true, expect_true_2,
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
    get_bool_assertion_failure_message, make_and_register_test_info,
};
use crate::third_party::libc__::src::src::string::to_string;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugScopeInfoTest {
    pub base: TestWithNativeContext,
}

rt::derives!(DebugScopeInfoTest, base: TestWithNativeContext);

impl DebugScopeInfoTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(DEBUG_SCOPE_INFO_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParsedScript {
    pub compile_state: unique_ptr<UnoptimizedCompileState, default_delete<UnoptimizedCompileState>>,
    pub reusable_state: unique_ptr<ReusableUnoptimizedCompileState, default_delete<ReusableUnoptimizedCompileState>>,
    pub info: unique_ptr<ParseInfo, default_delete<ParseInfo>>,
    pub scope_info: Handle_2<DebugScriptScopeInfo>,
}

impl ParsedScript {
    #[inline]
    pub unsafe fn script_scope(&self) -> Ptr<DeclarationScope> { self.info.literal().scope() }
}

impl rt::Destroy for ParsedScript {
    #[inline(always)]
    unsafe fn destroy(this: *mut ParsedScript) { ParsedScript::destroy(&*this) }
}

impl ParsedScript {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            compile_state: unique_ptr::new(),
            reusable_state: unique_ptr::new(),
            info: unique_ptr::new(),
            scope_info: Handle_2::new(),
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.info.destroy::<(), (), (), ()>();
        self.reusable_state.destroy::<(), (), (), ()>();
        self.compile_state.destroy::<(), (), (), ()>();
    }
}

impl DebugScopeInfoTest {
    #[inline]
    pub unsafe fn parse_and_serialize(&self, source: Ptr<i8>) -> ParsedScript {
        let mut result = ParsedScript::new();
        let _result = rt::guard(result.p());
        result.compile_state.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(make_unique::<
                _,
                unique_ptr<UnoptimizedCompileState, default_delete<UnoptimizedCompileState>>,
            >(UnoptimizedCompileState::new()))
            .0,
        ));
        result.reusable_state.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(make_unique_reusable_unoptimized_compile_state(self.isolate())).0,
        ));
        let source_str = self.isolate().factory().new_string_from_ascii_checked(source, AllocationType::Young);
        let script = self
            .isolate()
            .factory()
            .new_script(DirectHandleString::from_handle_string(source_str), ScriptEventType::Create);
        let flags = *Ptr::to(&mut UnoptimizedCompileFlags::for_script_compile(self.isolate(), script.deref()))
            .set_is_eager(true);
        result.info.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(make_unique_parse_info(
                self.isolate(),
                flags,
                result.compile_state.get(),
                result.reusable_state.get(),
            ))
            .0,
        ));
        check!(
            parse_program(
                result.info.get(),
                DirectHandle::from_handle(script),
                self.isolate(),
                ReportStatisticsMode::new(false)
            ),
            c"parsing::ParseProgram(result.info.get(), script, isolate(), parsing::ReportStatisticsMode{false})"
        );
        result.scope_info = serialize_debug_script_scope_info(self.isolate(), result.info.literal().scope());
        core::mem::forget(_result);
        result
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugScopeInfoTestVtable {
    pub destroy: unsafe fn(*mut DebugScopeInfoTest),
    pub delete: unsafe fn(*mut DebugScopeInfoTest),
    pub set_up: unsafe fn(*mut DebugScopeInfoTest),
    pub tear_down: unsafe fn(*mut DebugScopeInfoTest),
    pub test_body: unsafe fn(*mut DebugScopeInfoTest),
    pub setup: unsafe fn(*mut DebugScopeInfoTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEBUG_SCOPE_INFO_TEST_VTABLE: rt::Const<(rt::VTable<DebugScopeInfoTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DebugScopeInfoTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

pub unsafe fn verify_scope_tree_parity(ast_scope: Ptr<Scope>, debug_scope: DebugScriptScope) {
    expect_eq!(
        Ptr::to(&mut ast_scope.start_position()),
        Ptr::to(&mut debug_scope.start_position()),
        i32,
        i32,
        c"ast_scope->start_position()",
        c"debug_scope.start_position()",
        c"../../test/unittests/debug/debug-scope-info-unittest.cc",
        65
    );
    expect_eq!(
        Ptr::to(&mut ast_scope.end_position()),
        Ptr::to(&mut debug_scope.end_position()),
        i32,
        i32,
        c"ast_scope->end_position()",
        c"debug_scope.end_position()",
        c"../../test/unittests/debug/debug-scope-info-unittest.cc",
        66
    );
    expect_eq!(
        Ptr::to(&mut ast_scope.scope_type()),
        Ptr::to(&mut debug_scope.scope_type()),
        ScopeType,
        ScopeType,
        c"ast_scope->scope_type()",
        c"debug_scope.scope_type()",
        c"../../test/unittests/debug/debug-scope-info-unittest.cc",
        67
    );
    expect_eq!(
        Ptr::to(&mut ast_scope.is_script_scope()),
        Ptr::to(&mut debug_scope.is_script_scope()),
        bool,
        bool,
        c"ast_scope->is_script_scope()",
        c"debug_scope.is_script_scope()",
        c"../../test/unittests/debug/debug-scope-info-unittest.cc",
        68
    );
    expect_eq!(
        Ptr::to(&mut ast_scope.is_function_scope()),
        Ptr::to(&mut debug_scope.is_function_scope()),
        bool,
        bool,
        c"ast_scope->is_function_scope()",
        c"debug_scope.is_function_scope()",
        c"../../test/unittests/debug/debug-scope-info-unittest.cc",
        69
    );
    expect_eq!(
        Ptr::to(&mut ast_scope.is_block_scope()),
        Ptr::to(&mut debug_scope.is_block_scope()),
        bool,
        bool,
        c"ast_scope->is_block_scope()",
        c"debug_scope.is_block_scope()",
        c"../../test/unittests/debug/debug-scope-info-unittest.cc",
        70
    );
    expect_eq!(
        Ptr::to(&mut ast_scope.is_declaration_scope()),
        Ptr::to(&mut debug_scope.is_declaration_scope()),
        bool,
        bool,
        c"ast_scope->is_declaration_scope()",
        c"debug_scope.is_declaration_scope()",
        c"../../test/unittests/debug/debug-scope-info-unittest.cc",
        72
    );
    expect_eq!(
        Ptr::to(&mut ast_scope.is_class_scope()),
        Ptr::to(&mut debug_scope.is_class_scope()),
        bool,
        bool,
        c"ast_scope->is_class_scope()",
        c"debug_scope.is_class_scope()",
        c"../../test/unittests/debug/debug-scope-info-unittest.cc",
        73
    );
    expect_eq!(
        Ptr::to(&mut ast_scope.is_with_scope()),
        Ptr::to(&mut debug_scope.is_with_scope()),
        bool,
        bool,
        c"ast_scope->is_with_scope()",
        c"debug_scope.is_with_scope()",
        c"../../test/unittests/debug/debug-scope-info-unittest.cc",
        74
    );
    expect_eq!(
        Ptr::to(&mut ast_scope.is_module_scope()),
        Ptr::to(&mut debug_scope.is_module_scope()),
        bool,
        bool,
        c"ast_scope->is_module_scope()",
        c"debug_scope.is_module_scope()",
        c"../../test/unittests/debug/debug-scope-info-unittest.cc",
        75
    );
    expect_eq!(
        Ptr::to(&mut ast_scope.is_eval_scope()),
        Ptr::to(&mut debug_scope.is_eval_scope()),
        bool,
        bool,
        c"ast_scope->is_eval_scope()",
        c"debug_scope.is_eval_scope()",
        c"../../test/unittests/debug/debug-scope-info-unittest.cc",
        76
    );
    expect_eq!(
        Ptr::to(&mut ast_scope.is_catch_scope()),
        Ptr::to(&mut debug_scope.is_catch_scope()),
        bool,
        bool,
        c"ast_scope->is_catch_scope()",
        c"debug_scope.is_catch_scope()",
        c"../../test/unittests/debug/debug-scope-info-unittest.cc",
        77
    );
    expect_eq!(
        Ptr::to(&mut ast_scope.is_repl_mode_scope()),
        Ptr::to(&mut debug_scope.is_repl_mode_scope()),
        bool,
        bool,
        c"ast_scope->is_repl_mode_scope()",
        c"debug_scope.is_repl_mode_scope()",
        c"../../test/unittests/debug/debug-scope-info-unittest.cc",
        78
    );
    expect_eq!(
        Ptr::to(&mut ast_scope.is_hidden()),
        Ptr::to(&mut debug_scope.is_hidden()),
        bool,
        bool,
        c"ast_scope->is_hidden()",
        c"debug_scope.is_hidden()",
        c"../../test/unittests/debug/debug-scope-info-unittest.cc",
        79
    );
    expect_eq!(
        Ptr::to(&mut ast_scope.language_mode()),
        Ptr::to(&mut debug_scope.language_mode()),
        LanguageMode,
        LanguageMode,
        c"ast_scope->language_mode()",
        c"debug_scope.language_mode()",
        c"../../test/unittests/debug/debug-scope-info-unittest.cc",
        80
    );
    expect_eq!(
        Ptr::to(&mut ast_scope.has_this_reference()),
        Ptr::to(&mut debug_scope.has_this_reference()),
        bool,
        bool,
        c"ast_scope->HasThisReference()",
        c"debug_scope.has_this_reference()",
        c"../../test/unittests/debug/debug-scope-info-unittest.cc",
        81
    );
    expect_eq!(
        Ptr::to(&mut ast_scope.needs_context()),
        Ptr::to(&mut debug_scope.needs_context()),
        bool,
        bool,
        c"ast_scope->NeedsContext()",
        c"debug_scope.needs_context()",
        c"../../test/unittests/debug/debug-scope-info-unittest.cc",
        82
    );
    if ast_scope.needs_context() {
        expect_eq_2!(
            Ptr::to(&mut ast_scope.unique_id_in_script()),
            Ptr::to(&mut debug_scope.unique_id_in_script()),
            i32,
            i32,
            c"ast_scope->UniqueIdInScript()",
            c"debug_scope.unique_id_in_script()",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            84
        );
    } else {
        expect_eq_2!(
            Ptr::to(&mut -3),
            Ptr::to(&mut debug_scope.unique_id_in_script()),
            i32,
            i32,
            c"-3",
            c"debug_scope.unique_id_in_script()",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            86
        );
    }
    if ast_scope.is_declaration_scope() {
        let decl = ast_scope.as_declaration_scope_mut();
        expect_eq!(
            Ptr::to(&mut decl.is_arrow_scope()),
            Ptr::to(&mut debug_scope.is_arrow_scope()),
            bool,
            bool,
            c"decl->is_arrow_scope()",
            c"debug_scope.is_arrow_scope()",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            90
        );
        expect_eq!(
            Ptr::to(&mut decl.has_this_declaration()),
            Ptr::to(&mut debug_scope.has_this_declaration()),
            bool,
            bool,
            c"decl->has_this_declaration()",
            c"debug_scope.has_this_declaration()",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            91
        );
        expect_eq!(
            Ptr::to(&mut decl.has_simple_parameters()),
            Ptr::to(&mut debug_scope.has_simple_parameters()),
            bool,
            bool,
            c"decl->has_simple_parameters()",
            c"debug_scope.has_simple_parameters()",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            93
        );
        expect_eq!(
            Ptr::to(&mut decl.sloppy_eval_can_extend_vars()),
            Ptr::to(&mut debug_scope.sloppy_eval_can_extend_vars()),
            bool,
            bool,
            c"decl->sloppy_eval_can_extend_vars()",
            c"debug_scope.sloppy_eval_can_extend_vars()",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            95
        );
        if decl.has_this_declaration() {
            let var = decl.receiver();
            let expected_info: VariableAllocationInfo = if matches!(var.location(), VariableLocation::CONTEXT) {
                VariableAllocationInfo::CONTEXT
            } else {
                VariableAllocationInfo::STACK
            };
            expect_eq_2!(Ptr::to(&mut debug_scope.receiver_info()), Ptr::to(&mut pair::with_u1(expected_info, var.index())), pair<VariableAllocationInfo, i32>, pair<VariableAllocationInfo, i32>, c"debug_scope.receiver_info()", c"(std::pair{expected_info, var->index()})", c"../../test/unittests/debug/debug-scope-info-unittest.cc", 103);
        }
        if !decl.arguments().is_null() {
            expect_true!(
                debug_scope.has_arguments(),
                c"../../test/unittests/debug/debug-scope-info-unittest.cc",
                c"debug_scope.has_arguments()",
                106
            );
            let var = decl.arguments();
            let expected_info: VariableAllocationInfo = if matches!(var.location(), VariableLocation::CONTEXT) {
                VariableAllocationInfo::CONTEXT
            } else {
                VariableAllocationInfo::STACK
            };
            expect_eq_2!(Ptr::to(&mut debug_scope.arguments_info()), Ptr::to(&mut pair::with_u1(expected_info, var.index())), pair<VariableAllocationInfo, i32>, pair<VariableAllocationInfo, i32>, c"debug_scope.arguments_info()", c"(std::pair{expected_info, var->index()})", c"../../test/unittests/debug/debug-scope-info-unittest.cc", 113);
        } else {
            expect_false!(
                debug_scope.has_arguments(),
                c"../../test/unittests/debug/debug-scope-info-unittest.cc",
                c"debug_scope.has_arguments()",
                115
            );
            expect_eq_2!(Ptr::to(&mut debug_scope.arguments_info()), Ptr::to(&mut pair::<VariableAllocationInfo, i32>::with_u1(VariableAllocationInfo::NONE, -1)), pair<VariableAllocationInfo, i32>, pair<VariableAllocationInfo, i32>, c"debug_scope.arguments_info()", c"(std::pair{VariableAllocationInfo::NONE, -1})", c"../../test/unittests/debug/debug-scope-info-unittest.cc", 117);
        }
        if !decl.function_var().is_null() {
            expect_true!(
                debug_scope.has_function_variable(),
                c"../../test/unittests/debug/debug-scope-info-unittest.cc",
                c"debug_scope.has_function_variable()",
                120
            );
            let var = decl.function_var();
            let expected_info: VariableAllocationInfo = if matches!(var.location(), VariableLocation::CONTEXT) {
                VariableAllocationInfo::CONTEXT
            } else {
                VariableAllocationInfo::STACK
            };
            expect_eq!(Ptr::to(&mut debug_scope.function_variable_info()), Ptr::to(&mut pair::with_u1(expected_info, var.index())), pair<VariableAllocationInfo, i32>, pair<VariableAllocationInfo, i32>, c"debug_scope.function_variable_info()", c"(std::pair{expected_info, var->index()})", c"../../test/unittests/debug/debug-scope-info-unittest.cc", 127);
            expect_true_2!(
                debug_scope.function_variable_name().equals(Tagged::from_tagged(var.name().deref())),
                c"../../test/unittests/debug/debug-scope-info-unittest.cc",
                c"debug_scope.function_variable_name()->Equals(*var->name())",
                128
            );
        } else {
            expect_false!(
                debug_scope.has_function_variable(),
                c"../../test/unittests/debug/debug-scope-info-unittest.cc",
                c"debug_scope.has_function_variable()",
                130
            );
            expect_eq!(Ptr::to(&mut debug_scope.function_variable_info()), Ptr::to(&mut pair::<VariableAllocationInfo, i32>::with_u1(VariableAllocationInfo::NONE, -1)), pair<VariableAllocationInfo, i32>, pair<VariableAllocationInfo, i32>, c"debug_scope.function_variable_info()", c"(std::pair{VariableAllocationInfo::NONE, -1})", c"../../test/unittests/debug/debug-scope-info-unittest.cc", 132);
            expect_true_2!(
                debug_scope.function_variable_name().base.is_null(),
                c"../../test/unittests/debug/debug-scope-info-unittest.cc",
                c"debug_scope.function_variable_name().is_null()",
                133
            );
        }
    } else {
        expect_false!(
            debug_scope.is_arrow_scope(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"debug_scope.is_arrow_scope()",
            136
        );
        expect_false!(
            debug_scope.has_this_declaration(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"debug_scope.has_this_declaration()",
            137
        );
        expect_false!(
            debug_scope.has_simple_parameters(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"debug_scope.has_simple_parameters()",
            138
        );
        expect_false!(
            debug_scope.has_arguments(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"debug_scope.has_arguments()",
            139
        );
        expect_false!(
            debug_scope.has_function_variable(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"debug_scope.has_function_variable()",
            140
        );
        expect_false!(
            debug_scope.sloppy_eval_can_extend_vars(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"debug_scope.sloppy_eval_can_extend_vars()",
            141
        );
        expect_eq!(Ptr::to(&mut debug_scope.receiver_info()), Ptr::to(&mut pair::<VariableAllocationInfo, i32>::with_u1(VariableAllocationInfo::NONE, -1)), pair<VariableAllocationInfo, i32>, pair<VariableAllocationInfo, i32>, c"debug_scope.receiver_info()", c"(std::pair{VariableAllocationInfo::NONE, -1})", c"../../test/unittests/debug/debug-scope-info-unittest.cc", 143);
        expect_eq!(Ptr::to(&mut debug_scope.arguments_info()), Ptr::to(&mut pair::<VariableAllocationInfo, i32>::with_u1(VariableAllocationInfo::NONE, -1)), pair<VariableAllocationInfo, i32>, pair<VariableAllocationInfo, i32>, c"debug_scope.arguments_info()", c"(std::pair{VariableAllocationInfo::NONE, -1})", c"../../test/unittests/debug/debug-scope-info-unittest.cc", 145);
        expect_eq!(Ptr::to(&mut debug_scope.function_variable_info()), Ptr::to(&mut pair::<VariableAllocationInfo, i32>::with_u1(VariableAllocationInfo::NONE, -1)), pair<VariableAllocationInfo, i32>, pair<VariableAllocationInfo, i32>, c"debug_scope.function_variable_info()", c"(std::pair{VariableAllocationInfo::NONE, -1})", c"../../test/unittests/debug/debug-scope-info-unittest.cc", 147);
        expect_true_2!(
            debug_scope.function_variable_name().base.is_null(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"debug_scope.function_variable_name().is_null()",
            148
        );
    }
    let ast_var_count =
        checked_cast_i32_isize(distance_2(ast_scope.locals().begin_mut(), ast_scope.locals().end_mut()));
    expect_eq!(
        ast_var_count.p(),
        Ptr::to(&mut debug_scope.variable_count()),
        i32,
        i32,
        c"ast_var_count",
        c"debug_scope.variable_count()",
        c"../../test/unittests/debug/debug-scope-info-unittest.cc",
        153
    );
    let mut var_idx: i32 = 0;
    let range = ast_scope.locals();
    let begin = range.begin_mut();
    let end = range.end_mut();
    while !begin.eq(end) {
        let ast_var = *begin.deref();
        let debug_var = debug_scope.variable(var_idx);
        var_idx = var_idx.wrapping_add(1);
        expect_eq!(
            Ptr::to(&mut ast_var.location()),
            debug_var.location.p(),
            VariableLocation,
            VariableLocation,
            c"ast_var->location()",
            c"debug_var.location",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            158
        );
        expect_eq!(
            Ptr::to(&mut ast_var.mode()),
            debug_var.mode.p(),
            VariableMode,
            VariableMode,
            c"ast_var->mode()",
            c"debug_var.mode",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            159
        );
        expect_eq!(
            Ptr::to(&mut ast_var.index()),
            debug_var.index.p(),
            i32,
            i32,
            c"ast_var->index()",
            c"debug_var.index",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            160
        );
        expect_eq!(
            Ptr::to(&mut ast_var.initializer_position()),
            debug_var.initializer_position.p(),
            i32,
            i32,
            c"ast_var->initializer_position()",
            c"debug_var.initializer_position",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            161
        );
        let raw = ast_var.raw_name();
        // Keep in sync with ScopeInfo::variable_is_synthetic() in
        // src/objects/scope-info.cc.
        let expected_synthetic = !raw.is_null()
            && (raw.is_empty()
                || raw.first_character() == b'.' as u16
                || raw.is_private_name()
                || raw.is_one_byte_equal_to(c"this".p()));
        expect_eq!(
            expected_synthetic.p(),
            debug_var.is_synthetic.p(),
            bool,
            bool,
            c"expected_synthetic",
            c"debug_var.is_synthetic",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            169
        );
        // Keep in sync with Variable::is_receiver() in src/ast/variables.h.
        let expected_receiver = ast_var.is_parameter() && ast_var.is_receiver();
        expect_eq!(
            expected_receiver.p(),
            debug_var.is_receiver.p(),
            bool,
            bool,
            c"expected_receiver",
            c"debug_var.is_receiver",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            172
        );
        let expected_hole_init_elided =
            matches!(ast_var.initialization_flag(), InitializationFlag::NeedsInitialization)
                && !ast_var.binding_needs_init();
        expect_eq!(
            expected_hole_init_elided.p(),
            debug_var.is_hole_initialization_elided.p(),
            bool,
            bool,
            c"expected_hole_init_elided",
            c"debug_var.is_hole_initialization_elided",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            177
        );
        if !raw.is_null() {
            assert_false!(
                debug_var.name.base.is_null(),
                c"../../test/unittests/debug/debug-scope-info-unittest.cc",
                c"debug_var.name.is_null()",
                179
            );
            expect_true_2!(
                debug_var.name.equals(Tagged::from_tagged(ast_var.name().deref())),
                c"../../test/unittests/debug/debug-scope-info-unittest.cc",
                c"debug_var.name->Equals(*ast_var->name())",
                180
            );
        } else {
            expect_true_2!(
                debug_var.name.base.is_null(),
                c"../../test/unittests/debug/debug-scope-info-unittest.cc",
                c"debug_var.name.is_null()",
                182
            );
        }
        begin.inc();
    }
    let mut ast_child = ast_scope.inner_scope();
    let mut debug_child = debug_scope.first_child();
    while !ast_child.is_null() {
        assert_true!(
            debug_child.base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"debug_child.has_value()",
            190
        );
        expect_true!(
            debug_child.arrow_mut_2().parent().base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"debug_child->parent().has_value()",
            191
        );
        expect_eq!(
            Ptr::to(&mut Ptr::to(&mut debug_child.arrow_mut_2().parent()).arrow_mut_2().scope_index()),
            Ptr::to(&mut debug_scope.scope_index()),
            i32,
            i32,
            c"debug_child->parent()->scope_index()",
            c"debug_scope.scope_index()",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            192
        );
        verify_scope_tree_parity(ast_child, *debug_child.deref_mut());
        ast_child = ast_child.sibling();
        debug_child = debug_child.arrow_mut_2().next_sibling();
    }
    expect_false_2!(
        debug_child.base.has_value_2(),
        c"../../test/unittests/debug/debug-scope-info-unittest.cc",
        c"debug_child.has_value()",
        197
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugScopeInfoTestEmptyScriptTest {
    pub base: DebugScopeInfoTest,
}

rt::derives!(DebugScopeInfoTestEmptyScriptTest, base: DebugScopeInfoTest);

impl DebugScopeInfoTestEmptyScriptTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        rt::scoped!(ParsedScript, parsed = self.parse_and_serialize(Ptr::new(rt::EMPTY.as_ptr())));
        let info = <DirectHandle<DebugScriptScopeInfo>>::from_handle(parsed.scope_info);
        let root = DebugScriptScope::from_index(info, 0);
        expect_eq!(
            Ptr::to(&mut root.scope_index()),
            Ptr::to(&mut 0),
            i32,
            i32,
            c"root.scope_index()",
            c"0",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            208
        );
        expect_eq!(
            Ptr::to(&mut root.start_position()),
            Ptr::to(&mut 0),
            i32,
            i32,
            c"root.start_position()",
            c"0",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            209
        );
        expect_eq!(
            Ptr::to(&mut root.end_position()),
            Ptr::to(&mut 0),
            i32,
            i32,
            c"root.end_position()",
            c"0",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            210
        );
        expect_eq!(
            Ptr::to(&mut root.scope_type()),
            Ptr::to(&mut ScopeType::SCRIPT_SCOPE),
            ScopeType,
            ScopeType,
            c"root.scope_type()",
            c"ScopeType::SCRIPT_SCOPE",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            211
        );
        expect_true!(
            root.is_script_scope(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"root.is_script_scope()",
            212
        );
        expect_false!(
            root.is_function_scope(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"root.is_function_scope()",
            213
        );
        expect_false!(
            root.is_block_scope(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"root.is_block_scope()",
            214
        );
        expect_true!(
            root.is_declaration_scope(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"root.is_declaration_scope()",
            215
        );
        expect_false!(
            root.parent().base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"root.parent().has_value()",
            216
        );
        expect_false!(
            root.first_child().base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"root.first_child().has_value()",
            217
        );
        expect_false!(
            root.next_sibling().base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"root.next_sibling().has_value()",
            218
        );
        verify_scope_tree_parity(parsed.script_scope().cast(), root);
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"DebugScopeInfoTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"EmptyScript".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    202,
                ))
                .0,
            ),
            get_type_id_debug_scope_info_test(),
            SuiteApiResolver::<DebugScopeInfoTest>::get_set_up_case_or_suite(
                c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(),
                202,
            ),
            SuiteApiResolver::<DebugScopeInfoTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(),
                202,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrDebugScopeInfoTestEmptyScriptTest>(
                    TestFactoryImpl::<DebugScopeInfoTestEmptyScriptTest>::new_debug_scope_info_test_empty_script_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl DebugScopeInfoTestEmptyScriptTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DebugScopeInfoTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(DEBUG_SCOPE_INFO_TEST_EMPTY_SCRIPT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DebugScopeInfoTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugScopeInfoTestEmptyScriptTestVtable {
    pub destroy: unsafe fn(*mut DebugScopeInfoTestEmptyScriptTest),
    pub delete: unsafe fn(*mut DebugScopeInfoTestEmptyScriptTest),
    pub set_up: unsafe fn(*mut DebugScopeInfoTestEmptyScriptTest),
    pub tear_down: unsafe fn(*mut DebugScopeInfoTestEmptyScriptTest),
    pub test_body: unsafe fn(*mut DebugScopeInfoTestEmptyScriptTest),
    pub setup: unsafe fn(*mut DebugScopeInfoTestEmptyScriptTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEBUG_SCOPE_INFO_TEST_EMPTY_SCRIPT_TEST_VTABLE: rt::Const<(
    rt::VTable<DebugScopeInfoTestEmptyScriptTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DebugScopeInfoTestEmptyScriptTestVtable {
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
pub struct DebugScopeInfoTestSingleScriptScopeTest {
    pub base: DebugScopeInfoTest,
}

rt::derives!(DebugScopeInfoTestSingleScriptScopeTest, base: DebugScopeInfoTest);

impl DebugScopeInfoTestSingleScriptScopeTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        rt::scoped!(ParsedScript, parsed = self.parse_and_serialize(c"let x = 1;".p()));
        let info = <DirectHandle<DebugScriptScopeInfo>>::from_handle(parsed.scope_info);
        let root = DebugScriptScope::from_index(info, 0);
        expect_eq!(
            Ptr::to(&mut root.scope_index()),
            Ptr::to(&mut 0),
            i32,
            i32,
            c"root.scope_index()",
            c"0",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            229
        );
        expect_eq!(
            Ptr::to(&mut root.start_position()),
            Ptr::to(&mut 0),
            i32,
            i32,
            c"root.start_position()",
            c"0",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            230
        );
        expect_eq!(
            Ptr::to(&mut root.end_position()),
            Ptr::to(&mut 10),
            i32,
            i32,
            c"root.end_position()",
            c"10",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            231
        );
        expect_eq!(
            Ptr::to(&mut root.scope_type()),
            Ptr::to(&mut ScopeType::SCRIPT_SCOPE),
            ScopeType,
            ScopeType,
            c"root.scope_type()",
            c"ScopeType::SCRIPT_SCOPE",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            232
        );
        expect_true!(
            root.is_script_scope(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"root.is_script_scope()",
            233
        );
        expect_false!(
            root.is_function_scope(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"root.is_function_scope()",
            234
        );
        expect_false!(
            root.is_block_scope(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"root.is_block_scope()",
            235
        );
        expect_true!(
            root.is_declaration_scope(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"root.is_declaration_scope()",
            236
        );
        expect_false!(
            root.parent().base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"root.parent().has_value()",
            237
        );
        expect_false!(
            root.first_child().base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"root.first_child().has_value()",
            238
        );
        expect_false!(
            root.next_sibling().base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"root.next_sibling().has_value()",
            239
        );
        verify_scope_tree_parity(parsed.script_scope().cast(), root);
    }
}

pub static DEBUG_SCOPE_INFO_TEST_SINGLE_SCRIPT_SCOPE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_debug_scope_info_test_single_script_scope_test_test_info() {
    *DEBUG_SCOPE_INFO_TEST_SINGLE_SCRIPT_SCOPE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DebugScopeInfoTest".p(), rt::zeroed!(allocator<i8>))).0), c"SingleScriptScope".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 223)).0), get_type_id_debug_scope_info_test(), SuiteApiResolver::<DebugScopeInfoTest>::get_set_up_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 223), SuiteApiResolver::<DebugScopeInfoTest>::get_tear_down_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 223), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDebugScopeInfoTestSingleScriptScopeTest>(TestFactoryImpl::<DebugScopeInfoTestSingleScriptScopeTest>::new_debug_scope_info_test_single_script_scope_test())).0).release().cast())
    };
}

impl DebugScopeInfoTestSingleScriptScopeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DebugScopeInfoTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEBUG_SCOPE_INFO_TEST_SINGLE_SCRIPT_SCOPE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DebugScopeInfoTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugScopeInfoTestSingleScriptScopeTestVtable {
    pub destroy: unsafe fn(*mut DebugScopeInfoTestSingleScriptScopeTest),
    pub delete: unsafe fn(*mut DebugScopeInfoTestSingleScriptScopeTest),
    pub set_up: unsafe fn(*mut DebugScopeInfoTestSingleScriptScopeTest),
    pub tear_down: unsafe fn(*mut DebugScopeInfoTestSingleScriptScopeTest),
    pub test_body: unsafe fn(*mut DebugScopeInfoTestSingleScriptScopeTest),
    pub setup: unsafe fn(*mut DebugScopeInfoTestSingleScriptScopeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEBUG_SCOPE_INFO_TEST_SINGLE_SCRIPT_SCOPE_TEST_VTABLE: rt::Const<(
    rt::VTable<DebugScopeInfoTestSingleScriptScopeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DebugScopeInfoTestSingleScriptScopeTestVtable {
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
pub struct DebugScopeInfoTestNestedBlockScopesTest {
    pub base: DebugScopeInfoTest,
}

rt::derives!(DebugScopeInfoTestNestedBlockScopesTest, base: DebugScopeInfoTest);

impl DebugScopeInfoTestNestedBlockScopesTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        rt::scoped!(ParsedScript, parsed = self.parse_and_serialize(c"{ let a = 1; } { let b = 2; }".p()));
        let info = <DirectHandle<DebugScriptScopeInfo>>::from_handle(parsed.scope_info);
        // Script scope (0)
        let s0 = DebugScriptScope::from_index(info, 0);
        expect_eq!(
            Ptr::to(&mut s0.scope_index()),
            Ptr::to(&mut 0),
            i32,
            i32,
            c"s0.scope_index()",
            c"0",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            251
        );
        expect_eq!(
            Ptr::to(&mut s0.start_position()),
            Ptr::to(&mut 0),
            i32,
            i32,
            c"s0.start_position()",
            c"0",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            252
        );
        expect_eq!(
            Ptr::to(&mut s0.end_position()),
            Ptr::to(&mut 29),
            i32,
            i32,
            c"s0.end_position()",
            c"29",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            253
        );
        expect_eq!(
            Ptr::to(&mut s0.scope_type()),
            Ptr::to(&mut ScopeType::SCRIPT_SCOPE),
            ScopeType,
            ScopeType,
            c"s0.scope_type()",
            c"ScopeType::SCRIPT_SCOPE",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            254
        );
        expect_true!(
            s0.is_script_scope(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"s0.is_script_scope()",
            255
        );
        expect_false!(
            s0.is_block_scope(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"s0.is_block_scope()",
            256
        );
        expect_false!(
            s0.parent().base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"s0.parent().has_value()",
            257
        );
        expect_false!(
            s0.next_sibling().base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"s0.next_sibling().has_value()",
            258
        );
        assert_true!(
            s0.first_child().base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"s0.first_child().has_value()",
            259
        );
        expect_eq!(
            Ptr::to(&mut Ptr::to(&mut s0.first_child()).arrow_mut_2().scope_index()),
            Ptr::to(&mut 1),
            i32,
            i32,
            c"s0.first_child()->scope_index()",
            c"1",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            260
        );
        // Block 2 scope (1)
        let s1 = DebugScriptScope::from_index(info, 1);
        expect_eq!(
            Ptr::to(&mut s1.scope_index()),
            Ptr::to(&mut 1),
            i32,
            i32,
            c"s1.scope_index()",
            c"1",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            264
        );
        expect_eq!(
            Ptr::to(&mut s1.start_position()),
            Ptr::to(&mut 15),
            i32,
            i32,
            c"s1.start_position()",
            c"15",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            265
        );
        expect_eq!(
            Ptr::to(&mut s1.end_position()),
            Ptr::to(&mut 29),
            i32,
            i32,
            c"s1.end_position()",
            c"29",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            266
        );
        expect_eq!(
            Ptr::to(&mut s1.scope_type()),
            Ptr::to(&mut ScopeType::BLOCK_SCOPE),
            ScopeType,
            ScopeType,
            c"s1.scope_type()",
            c"ScopeType::BLOCK_SCOPE",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            267
        );
        expect_true!(
            s1.is_block_scope(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"s1.is_block_scope()",
            268
        );
        expect_false!(
            s1.is_script_scope(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"s1.is_script_scope()",
            269
        );
        assert_true!(
            s1.parent().base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"s1.parent().has_value()",
            270
        );
        expect_eq!(
            Ptr::to(&mut Ptr::to(&mut s1.parent()).arrow_mut_2().scope_index()),
            Ptr::to(&mut 0),
            i32,
            i32,
            c"s1.parent()->scope_index()",
            c"0",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            271
        );
        expect_false!(
            s1.first_child().base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"s1.first_child().has_value()",
            272
        );
        assert_true!(
            s1.next_sibling().base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"s1.next_sibling().has_value()",
            273
        );
        expect_eq!(
            Ptr::to(&mut Ptr::to(&mut s1.next_sibling()).arrow_mut_2().scope_index()),
            Ptr::to(&mut 2),
            i32,
            i32,
            c"s1.next_sibling()->scope_index()",
            c"2",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            274
        );
        // Block 1 scope (2)
        let s2 = DebugScriptScope::from_index(info, 2);
        expect_eq!(
            Ptr::to(&mut s2.scope_index()),
            Ptr::to(&mut 2),
            i32,
            i32,
            c"s2.scope_index()",
            c"2",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            278
        );
        expect_eq!(
            Ptr::to(&mut s2.start_position()),
            Ptr::to(&mut 0),
            i32,
            i32,
            c"s2.start_position()",
            c"0",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            279
        );
        expect_eq!(
            Ptr::to(&mut s2.end_position()),
            Ptr::to(&mut 14),
            i32,
            i32,
            c"s2.end_position()",
            c"14",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            280
        );
        expect_eq!(
            Ptr::to(&mut s2.scope_type()),
            Ptr::to(&mut ScopeType::BLOCK_SCOPE),
            ScopeType,
            ScopeType,
            c"s2.scope_type()",
            c"ScopeType::BLOCK_SCOPE",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            281
        );
        expect_true!(
            s2.is_block_scope(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"s2.is_block_scope()",
            282
        );
        expect_false!(
            s2.is_script_scope(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"s2.is_script_scope()",
            283
        );
        assert_true!(
            s2.parent().base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"s2.parent().has_value()",
            284
        );
        expect_eq!(
            Ptr::to(&mut Ptr::to(&mut s2.parent()).arrow_mut_2().scope_index()),
            Ptr::to(&mut 0),
            i32,
            i32,
            c"s2.parent()->scope_index()",
            c"0",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            285
        );
        expect_false!(
            s2.first_child().base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"s2.first_child().has_value()",
            286
        );
        expect_false!(
            s2.next_sibling().base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"s2.next_sibling().has_value()",
            287
        );
        verify_scope_tree_parity(parsed.script_scope().cast(), s0);
    }
}

pub static DEBUG_SCOPE_INFO_TEST_NESTED_BLOCK_SCOPES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_debug_scope_info_test_nested_block_scopes_test_test_info() {
    *DEBUG_SCOPE_INFO_TEST_NESTED_BLOCK_SCOPES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DebugScopeInfoTest".p(), rt::zeroed!(allocator<i8>))).0), c"NestedBlockScopes".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 244)).0), get_type_id_debug_scope_info_test(), SuiteApiResolver::<DebugScopeInfoTest>::get_set_up_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 244), SuiteApiResolver::<DebugScopeInfoTest>::get_tear_down_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 244), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDebugScopeInfoTestNestedBlockScopesTest>(TestFactoryImpl::<DebugScopeInfoTestNestedBlockScopesTest>::new_debug_scope_info_test_nested_block_scopes_test())).0).release().cast())
    };
}

impl DebugScopeInfoTestNestedBlockScopesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DebugScopeInfoTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEBUG_SCOPE_INFO_TEST_NESTED_BLOCK_SCOPES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DebugScopeInfoTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugScopeInfoTestNestedBlockScopesTestVtable {
    pub destroy: unsafe fn(*mut DebugScopeInfoTestNestedBlockScopesTest),
    pub delete: unsafe fn(*mut DebugScopeInfoTestNestedBlockScopesTest),
    pub set_up: unsafe fn(*mut DebugScopeInfoTestNestedBlockScopesTest),
    pub tear_down: unsafe fn(*mut DebugScopeInfoTestNestedBlockScopesTest),
    pub test_body: unsafe fn(*mut DebugScopeInfoTestNestedBlockScopesTest),
    pub setup: unsafe fn(*mut DebugScopeInfoTestNestedBlockScopesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEBUG_SCOPE_INFO_TEST_NESTED_BLOCK_SCOPES_TEST_VTABLE: rt::Const<(
    rt::VTable<DebugScopeInfoTestNestedBlockScopesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DebugScopeInfoTestNestedBlockScopesTestVtable {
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
pub struct DebugScopeInfoTestNestedFunctionScopesTest {
    pub base: DebugScopeInfoTest,
}

rt::derives!(DebugScopeInfoTestNestedFunctionScopesTest, base: DebugScopeInfoTest);

impl DebugScopeInfoTestNestedFunctionScopesTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        rt::scoped!(ParsedScript, parsed = self.parse_and_serialize(c"function foo() { { let x = 1; } }".p()));
        let info = <DirectHandle<DebugScriptScopeInfo>>::from_handle(parsed.scope_info);
        // Script scope (0)
        let s0 = DebugScriptScope::from_index(info, 0);
        expect_eq!(
            Ptr::to(&mut s0.scope_index()),
            Ptr::to(&mut 0),
            i32,
            i32,
            c"s0.scope_index()",
            c"0",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            299
        );
        expect_eq!(
            Ptr::to(&mut s0.start_position()),
            Ptr::to(&mut 0),
            i32,
            i32,
            c"s0.start_position()",
            c"0",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            300
        );
        expect_eq!(
            Ptr::to(&mut s0.end_position()),
            Ptr::to(&mut 33),
            i32,
            i32,
            c"s0.end_position()",
            c"33",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            301
        );
        expect_eq!(
            Ptr::to(&mut s0.scope_type()),
            Ptr::to(&mut ScopeType::SCRIPT_SCOPE),
            ScopeType,
            ScopeType,
            c"s0.scope_type()",
            c"ScopeType::SCRIPT_SCOPE",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            302
        );
        expect_true!(
            s0.is_script_scope(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"s0.is_script_scope()",
            303
        );
        expect_false!(
            s0.parent().base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"s0.parent().has_value()",
            304
        );
        expect_false!(
            s0.next_sibling().base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"s0.next_sibling().has_value()",
            305
        );
        assert_true!(
            s0.first_child().base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"s0.first_child().has_value()",
            306
        );
        expect_eq!(
            Ptr::to(&mut Ptr::to(&mut s0.first_child()).arrow_mut_2().scope_index()),
            Ptr::to(&mut 1),
            i32,
            i32,
            c"s0.first_child()->scope_index()",
            c"1",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            307
        );
        // Function foo scope (1)
        let s1 = DebugScriptScope::from_index(info, 1);
        expect_eq!(
            Ptr::to(&mut s1.scope_index()),
            Ptr::to(&mut 1),
            i32,
            i32,
            c"s1.scope_index()",
            c"1",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            311
        );
        expect_eq!(
            Ptr::to(&mut s1.start_position()),
            Ptr::to(&mut 12),
            i32,
            i32,
            c"s1.start_position()",
            c"12",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            312
        );
        expect_eq!(
            Ptr::to(&mut s1.end_position()),
            Ptr::to(&mut 33),
            i32,
            i32,
            c"s1.end_position()",
            c"33",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            313
        );
        expect_eq!(
            Ptr::to(&mut s1.scope_type()),
            Ptr::to(&mut ScopeType::FUNCTION_SCOPE),
            ScopeType,
            ScopeType,
            c"s1.scope_type()",
            c"ScopeType::FUNCTION_SCOPE",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            314
        );
        expect_true!(
            s1.is_function_scope(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"s1.is_function_scope()",
            315
        );
        expect_true!(
            s1.is_declaration_scope(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"s1.is_declaration_scope()",
            316
        );
        assert_true!(
            s1.parent().base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"s1.parent().has_value()",
            317
        );
        expect_eq!(
            Ptr::to(&mut Ptr::to(&mut s1.parent()).arrow_mut_2().scope_index()),
            Ptr::to(&mut 0),
            i32,
            i32,
            c"s1.parent()->scope_index()",
            c"0",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            318
        );
        expect_false!(
            s1.next_sibling().base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"s1.next_sibling().has_value()",
            319
        );
        assert_true!(
            s1.first_child().base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"s1.first_child().has_value()",
            320
        );
        expect_eq!(
            Ptr::to(&mut Ptr::to(&mut s1.first_child()).arrow_mut_2().scope_index()),
            Ptr::to(&mut 2),
            i32,
            i32,
            c"s1.first_child()->scope_index()",
            c"2",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            321
        );
        // Inner block scope (2)
        let s2 = DebugScriptScope::from_index(info, 2);
        expect_eq!(
            Ptr::to(&mut s2.scope_index()),
            Ptr::to(&mut 2),
            i32,
            i32,
            c"s2.scope_index()",
            c"2",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            325
        );
        expect_eq!(
            Ptr::to(&mut s2.start_position()),
            Ptr::to(&mut 17),
            i32,
            i32,
            c"s2.start_position()",
            c"17",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            326
        );
        expect_eq!(
            Ptr::to(&mut s2.end_position()),
            Ptr::to(&mut 31),
            i32,
            i32,
            c"s2.end_position()",
            c"31",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            327
        );
        expect_eq!(
            Ptr::to(&mut s2.scope_type()),
            Ptr::to(&mut ScopeType::BLOCK_SCOPE),
            ScopeType,
            ScopeType,
            c"s2.scope_type()",
            c"ScopeType::BLOCK_SCOPE",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            328
        );
        expect_true!(
            s2.is_block_scope(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"s2.is_block_scope()",
            329
        );
        expect_false!(
            s2.is_declaration_scope(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"s2.is_declaration_scope()",
            330
        );
        assert_true!(
            s2.parent().base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"s2.parent().has_value()",
            331
        );
        expect_eq!(
            Ptr::to(&mut Ptr::to(&mut s2.parent()).arrow_mut_2().scope_index()),
            Ptr::to(&mut 1),
            i32,
            i32,
            c"s2.parent()->scope_index()",
            c"1",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            332
        );
        expect_false!(
            s2.first_child().base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"s2.first_child().has_value()",
            333
        );
        expect_false!(
            s2.next_sibling().base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"s2.next_sibling().has_value()",
            334
        );
        verify_scope_tree_parity(parsed.script_scope().cast(), s0);
    }
}

pub static DEBUG_SCOPE_INFO_TEST_NESTED_FUNCTION_SCOPES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_debug_scope_info_test_nested_function_scopes_test_test_info() {
    *DEBUG_SCOPE_INFO_TEST_NESTED_FUNCTION_SCOPES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DebugScopeInfoTest".p(), rt::zeroed!(allocator<i8>))).0), c"NestedFunctionScopes".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 292)).0), get_type_id_debug_scope_info_test(), SuiteApiResolver::<DebugScopeInfoTest>::get_set_up_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 292), SuiteApiResolver::<DebugScopeInfoTest>::get_tear_down_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 292), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDebugScopeInfoTestNestedFunctionScopesTest>(TestFactoryImpl::<DebugScopeInfoTestNestedFunctionScopesTest>::new_debug_scope_info_test_nested_function_scopes_test())).0).release().cast())
    };
}

impl DebugScopeInfoTestNestedFunctionScopesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DebugScopeInfoTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEBUG_SCOPE_INFO_TEST_NESTED_FUNCTION_SCOPES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DebugScopeInfoTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugScopeInfoTestNestedFunctionScopesTestVtable {
    pub destroy: unsafe fn(*mut DebugScopeInfoTestNestedFunctionScopesTest),
    pub delete: unsafe fn(*mut DebugScopeInfoTestNestedFunctionScopesTest),
    pub set_up: unsafe fn(*mut DebugScopeInfoTestNestedFunctionScopesTest),
    pub tear_down: unsafe fn(*mut DebugScopeInfoTestNestedFunctionScopesTest),
    pub test_body: unsafe fn(*mut DebugScopeInfoTestNestedFunctionScopesTest),
    pub setup: unsafe fn(*mut DebugScopeInfoTestNestedFunctionScopesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEBUG_SCOPE_INFO_TEST_NESTED_FUNCTION_SCOPES_TEST_VTABLE: rt::Const<(
    rt::VTable<DebugScopeInfoTestNestedFunctionScopesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DebugScopeInfoTestNestedFunctionScopesTestVtable {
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
pub struct DebugScopeInfoTestDeeplyNestedScopesTest {
    pub base: DebugScopeInfoTest,
}

rt::derives!(DebugScopeInfoTestDeeplyNestedScopesTest, base: DebugScopeInfoTest);

impl DebugScopeInfoTestDeeplyNestedScopesTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        // Scopes: 0 = Script, 1 = Function outer, 2 = Block 1, 3 = Block 2
        rt::scoped!(
            ParsedScript,
            parsed = self.parse_and_serialize(c"function outer() { { let a = 1; { let nested = 42; } } }".p())
        );
        let info = <DirectHandle<DebugScriptScopeInfo>>::from_handle(parsed.scope_info);
        let script = DebugScriptScope::from_index(info, 0);
        expect_eq!(
            Ptr::to(&mut script.scope_type()),
            Ptr::to(&mut ScopeType::SCRIPT_SCOPE),
            ScopeType,
            ScopeType,
            c"script.scope_type()",
            c"ScopeType::SCRIPT_SCOPE",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            347
        );
        expect_false!(
            script.parent().base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"script.parent().has_value()",
            348
        );
        let func = script.first_child();
        assert_true!(
            func.base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"func.has_value()",
            351
        );
        expect_eq!(
            Ptr::to(&mut func.arrow_mut_2().scope_index()),
            Ptr::to(&mut 1),
            i32,
            i32,
            c"func->scope_index()",
            c"1",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            352
        );
        expect_eq!(
            Ptr::to(&mut func.arrow_mut_2().scope_type()),
            Ptr::to(&mut ScopeType::FUNCTION_SCOPE),
            ScopeType,
            ScopeType,
            c"func->scope_type()",
            c"ScopeType::FUNCTION_SCOPE",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            353
        );
        expect_true!(
            func.arrow_mut_2().parent().base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"func->parent().has_value()",
            354
        );
        expect_eq!(
            Ptr::to(&mut Ptr::to(&mut func.arrow_mut_2().parent()).arrow_mut_2().scope_index()),
            Ptr::to(&mut 0),
            i32,
            i32,
            c"func->parent()->scope_index()",
            c"0",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            355
        );
        let block1 = func.arrow_mut_2().first_child();
        assert_true!(
            block1.base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"block1.has_value()",
            358
        );
        expect_eq!(
            Ptr::to(&mut block1.arrow_mut_2().scope_index()),
            Ptr::to(&mut 2),
            i32,
            i32,
            c"block1->scope_index()",
            c"2",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            359
        );
        expect_eq!(
            Ptr::to(&mut block1.arrow_mut_2().scope_type()),
            Ptr::to(&mut ScopeType::BLOCK_SCOPE),
            ScopeType,
            ScopeType,
            c"block1->scope_type()",
            c"ScopeType::BLOCK_SCOPE",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            360
        );
        expect_true!(
            block1.arrow_mut_2().parent().base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"block1->parent().has_value()",
            361
        );
        expect_eq!(
            Ptr::to(&mut Ptr::to(&mut block1.arrow_mut_2().parent()).arrow_mut_2().scope_index()),
            Ptr::to(&mut 1),
            i32,
            i32,
            c"block1->parent()->scope_index()",
            c"1",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            362
        );
        let block2 = block1.arrow_mut_2().first_child();
        assert_true!(
            block2.base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"block2.has_value()",
            365
        );
        expect_eq!(
            Ptr::to(&mut block2.arrow_mut_2().scope_index()),
            Ptr::to(&mut 3),
            i32,
            i32,
            c"block2->scope_index()",
            c"3",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            366
        );
        expect_eq!(
            Ptr::to(&mut block2.arrow_mut_2().scope_type()),
            Ptr::to(&mut ScopeType::BLOCK_SCOPE),
            ScopeType,
            ScopeType,
            c"block2->scope_type()",
            c"ScopeType::BLOCK_SCOPE",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            367
        );
        expect_true!(
            block2.arrow_mut_2().parent().base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"block2->parent().has_value()",
            368
        );
        expect_eq!(
            Ptr::to(&mut Ptr::to(&mut block2.arrow_mut_2().parent()).arrow_mut_2().scope_index()),
            Ptr::to(&mut 2),
            i32,
            i32,
            c"block2->parent()->scope_index()",
            c"2",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            369
        );
        expect_false!(
            block2.arrow_mut_2().first_child().base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"block2->first_child().has_value()",
            370
        );
        expect_false!(
            block2.arrow_mut_2().next_sibling().base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"block2->next_sibling().has_value()",
            371
        );
        verify_scope_tree_parity(parsed.script_scope().cast(), script);
    }
}

pub static DEBUG_SCOPE_INFO_TEST_DEEPLY_NESTED_SCOPES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_debug_scope_info_test_deeply_nested_scopes_test_test_info() {
    *DEBUG_SCOPE_INFO_TEST_DEEPLY_NESTED_SCOPES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DebugScopeInfoTest".p(), rt::zeroed!(allocator<i8>))).0), c"DeeplyNestedScopes".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 339)).0), get_type_id_debug_scope_info_test(), SuiteApiResolver::<DebugScopeInfoTest>::get_set_up_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 339), SuiteApiResolver::<DebugScopeInfoTest>::get_tear_down_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 339), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDebugScopeInfoTestDeeplyNestedScopesTest>(TestFactoryImpl::<DebugScopeInfoTestDeeplyNestedScopesTest>::new_debug_scope_info_test_deeply_nested_scopes_test())).0).release().cast())
    };
}

impl DebugScopeInfoTestDeeplyNestedScopesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DebugScopeInfoTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEBUG_SCOPE_INFO_TEST_DEEPLY_NESTED_SCOPES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DebugScopeInfoTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugScopeInfoTestDeeplyNestedScopesTestVtable {
    pub destroy: unsafe fn(*mut DebugScopeInfoTestDeeplyNestedScopesTest),
    pub delete: unsafe fn(*mut DebugScopeInfoTestDeeplyNestedScopesTest),
    pub set_up: unsafe fn(*mut DebugScopeInfoTestDeeplyNestedScopesTest),
    pub tear_down: unsafe fn(*mut DebugScopeInfoTestDeeplyNestedScopesTest),
    pub test_body: unsafe fn(*mut DebugScopeInfoTestDeeplyNestedScopesTest),
    pub setup: unsafe fn(*mut DebugScopeInfoTestDeeplyNestedScopesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEBUG_SCOPE_INFO_TEST_DEEPLY_NESTED_SCOPES_TEST_VTABLE: rt::Const<(
    rt::VTable<DebugScopeInfoTestDeeplyNestedScopesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DebugScopeInfoTestDeeplyNestedScopesTestVtable {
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
pub struct DebugScopeInfoTestMultipleFunctionsAndSiblingsTest {
    pub base: DebugScopeInfoTest,
}

rt::derives!(DebugScopeInfoTestMultipleFunctionsAndSiblingsTest, base: DebugScopeInfoTest);

impl DebugScopeInfoTestMultipleFunctionsAndSiblingsTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        // Scopes: 0 = Script, 1 = Function f1, 2 = Function f2
        rt::scoped!(
            ParsedScript,
            parsed = self.parse_and_serialize(c"function f1() { let a = 1; } function f2() { let b = 2; }".p())
        );
        let info = <DirectHandle<DebugScriptScopeInfo>>::from_handle(parsed.scope_info);
        let script = DebugScriptScope::from_index(info, 0);
        expect_eq!(
            Ptr::to(&mut script.scope_type()),
            Ptr::to(&mut ScopeType::SCRIPT_SCOPE),
            ScopeType,
            ScopeType,
            c"script.scope_type()",
            c"ScopeType::SCRIPT_SCOPE",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            384
        );
        let f1 = script.first_child();
        assert_true!(
            f1.base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"f1.has_value()",
            387
        );
        expect_eq!(
            Ptr::to(&mut f1.arrow_mut_2().scope_index()),
            Ptr::to(&mut 1),
            i32,
            i32,
            c"f1->scope_index()",
            c"1",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            388
        );
        expect_eq!(
            Ptr::to(&mut f1.arrow_mut_2().scope_type()),
            Ptr::to(&mut ScopeType::FUNCTION_SCOPE),
            ScopeType,
            ScopeType,
            c"f1->scope_type()",
            c"ScopeType::FUNCTION_SCOPE",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            389
        );
        expect_true!(
            f1.arrow_mut_2().parent().base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"f1->parent().has_value()",
            390
        );
        expect_eq!(
            Ptr::to(&mut Ptr::to(&mut f1.arrow_mut_2().parent()).arrow_mut_2().scope_index()),
            Ptr::to(&mut 0),
            i32,
            i32,
            c"f1->parent()->scope_index()",
            c"0",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            391
        );
        let f2 = f1.arrow_mut_2().next_sibling();
        assert_true!(
            f2.base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"f2.has_value()",
            394
        );
        expect_eq!(
            Ptr::to(&mut f2.arrow_mut_2().scope_index()),
            Ptr::to(&mut 2),
            i32,
            i32,
            c"f2->scope_index()",
            c"2",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            395
        );
        expect_eq!(
            Ptr::to(&mut f2.arrow_mut_2().scope_type()),
            Ptr::to(&mut ScopeType::FUNCTION_SCOPE),
            ScopeType,
            ScopeType,
            c"f2->scope_type()",
            c"ScopeType::FUNCTION_SCOPE",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            396
        );
        expect_true!(
            f2.arrow_mut_2().parent().base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"f2->parent().has_value()",
            397
        );
        expect_eq!(
            Ptr::to(&mut Ptr::to(&mut f2.arrow_mut_2().parent()).arrow_mut_2().scope_index()),
            Ptr::to(&mut 0),
            i32,
            i32,
            c"f2->parent()->scope_index()",
            c"0",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            398
        );
        expect_false!(
            f2.arrow_mut_2().next_sibling().base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"f2->next_sibling().has_value()",
            399
        );
        verify_scope_tree_parity(parsed.script_scope().cast(), script);
    }
}

pub static DEBUG_SCOPE_INFO_TEST_MULTIPLE_FUNCTIONS_AND_SIBLINGS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_debug_scope_info_test_multiple_functions_and_siblings_test_test_info() {
    *DEBUG_SCOPE_INFO_TEST_MULTIPLE_FUNCTIONS_AND_SIBLINGS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DebugScopeInfoTest".p(), rt::zeroed!(allocator<i8>))).0), c"MultipleFunctionsAndSiblings".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 376)).0), get_type_id_debug_scope_info_test(), SuiteApiResolver::<DebugScopeInfoTest>::get_set_up_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 376), SuiteApiResolver::<DebugScopeInfoTest>::get_tear_down_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 376), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDebugScopeInfoTestMultipleFunctionsAndSiblingsTest>(TestFactoryImpl::<DebugScopeInfoTestMultipleFunctionsAndSiblingsTest>::new_debug_scope_info_test_multiple_functions_and_siblings_test())).0).release().cast())
    };
}

impl DebugScopeInfoTestMultipleFunctionsAndSiblingsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DebugScopeInfoTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEBUG_SCOPE_INFO_TEST_MULTIPLE_FUNCTIONS_AND_SIBLINGS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DebugScopeInfoTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugScopeInfoTestMultipleFunctionsAndSiblingsTestVtable {
    pub destroy: unsafe fn(*mut DebugScopeInfoTestMultipleFunctionsAndSiblingsTest),
    pub delete: unsafe fn(*mut DebugScopeInfoTestMultipleFunctionsAndSiblingsTest),
    pub set_up: unsafe fn(*mut DebugScopeInfoTestMultipleFunctionsAndSiblingsTest),
    pub tear_down: unsafe fn(*mut DebugScopeInfoTestMultipleFunctionsAndSiblingsTest),
    pub test_body: unsafe fn(*mut DebugScopeInfoTestMultipleFunctionsAndSiblingsTest),
    pub setup: unsafe fn(*mut DebugScopeInfoTestMultipleFunctionsAndSiblingsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEBUG_SCOPE_INFO_TEST_MULTIPLE_FUNCTIONS_AND_SIBLINGS_TEST_VTABLE: rt::Const<(
    rt::VTable<DebugScopeInfoTestMultipleFunctionsAndSiblingsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DebugScopeInfoTestMultipleFunctionsAndSiblingsTestVtable {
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
pub struct DebugScopeInfoTestArrowAndNormalFunctionScopeTest {
    pub base: DebugScopeInfoTest,
}

rt::derives!(DebugScopeInfoTestArrowAndNormalFunctionScopeTest, base: DebugScopeInfoTest);

impl DebugScopeInfoTestArrowAndNormalFunctionScopeTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        rt::scoped!(
            ParsedScript,
            parsed = self.parse_and_serialize(c"let fn = (x) => { return x + 1; }; function g() {}".p())
        );
        let info = <DirectHandle<DebugScriptScopeInfo>>::from_handle(parsed.scope_info);
        let script = DebugScriptScope::from_index(info, 0);
        expect_true!(
            script.is_script_scope(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"script.is_script_scope()",
            411
        );
        expect_false!(
            script.is_arrow_scope(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"script.is_arrow_scope()",
            412
        );
        expect_false!(
            script.has_this_declaration(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"script.has_this_declaration()",
            413
        );
        // Function g scope (1) - child scopes are prepended in AST
        let normal = script.first_child();
        assert_true!(
            normal.base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"normal.has_value()",
            417
        );
        expect_true!(
            normal.arrow_mut_2().is_function_scope(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"normal->is_function_scope()",
            418
        );
        expect_false!(
            normal.arrow_mut_2().is_arrow_scope(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"normal->is_arrow_scope()",
            419
        );
        expect_true!(
            normal.arrow_mut_2().has_this_declaration(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"normal->has_this_declaration()",
            420
        );
        // Arrow function fn scope (2)
        let arrow = normal.arrow_mut_2().next_sibling();
        assert_true!(
            arrow.base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"arrow.has_value()",
            424
        );
        expect_true!(
            arrow.arrow_mut_2().is_function_scope(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"arrow->is_function_scope()",
            425
        );
        expect_true!(
            arrow.arrow_mut_2().is_arrow_scope(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"arrow->is_arrow_scope()",
            426
        );
        expect_false!(
            arrow.arrow_mut_2().has_this_declaration(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"arrow->has_this_declaration()",
            427
        );
        expect_true!(
            arrow.arrow_mut_2().has_simple_parameters(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"arrow->has_simple_parameters()",
            428
        );
        verify_scope_tree_parity(parsed.script_scope().cast(), script);
    }
}

pub static DEBUG_SCOPE_INFO_TEST_ARROW_AND_NORMAL_FUNCTION_SCOPE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_debug_scope_info_test_arrow_and_normal_function_scope_test_test_info() {
    *DEBUG_SCOPE_INFO_TEST_ARROW_AND_NORMAL_FUNCTION_SCOPE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DebugScopeInfoTest".p(), rt::zeroed!(allocator<i8>))).0), c"ArrowAndNormalFunctionScope".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 404)).0), get_type_id_debug_scope_info_test(), SuiteApiResolver::<DebugScopeInfoTest>::get_set_up_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 404), SuiteApiResolver::<DebugScopeInfoTest>::get_tear_down_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 404), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDebugScopeInfoTestArrowAndNormalFunctionScopeTest>(TestFactoryImpl::<DebugScopeInfoTestArrowAndNormalFunctionScopeTest>::new_debug_scope_info_test_arrow_and_normal_function_scope_test())).0).release().cast())
    };
}

impl DebugScopeInfoTestArrowAndNormalFunctionScopeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DebugScopeInfoTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEBUG_SCOPE_INFO_TEST_ARROW_AND_NORMAL_FUNCTION_SCOPE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DebugScopeInfoTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugScopeInfoTestArrowAndNormalFunctionScopeTestVtable {
    pub destroy: unsafe fn(*mut DebugScopeInfoTestArrowAndNormalFunctionScopeTest),
    pub delete: unsafe fn(*mut DebugScopeInfoTestArrowAndNormalFunctionScopeTest),
    pub set_up: unsafe fn(*mut DebugScopeInfoTestArrowAndNormalFunctionScopeTest),
    pub tear_down: unsafe fn(*mut DebugScopeInfoTestArrowAndNormalFunctionScopeTest),
    pub test_body: unsafe fn(*mut DebugScopeInfoTestArrowAndNormalFunctionScopeTest),
    pub setup: unsafe fn(*mut DebugScopeInfoTestArrowAndNormalFunctionScopeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEBUG_SCOPE_INFO_TEST_ARROW_AND_NORMAL_FUNCTION_SCOPE_TEST_VTABLE: rt::Const<(
    rt::VTable<DebugScopeInfoTestArrowAndNormalFunctionScopeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DebugScopeInfoTestArrowAndNormalFunctionScopeTestVtable {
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
pub struct DebugScopeInfoTestStrictAndNonSimpleParamsTest {
    pub base: DebugScopeInfoTest,
}

rt::derives!(DebugScopeInfoTestStrictAndNonSimpleParamsTest, base: DebugScopeInfoTest);

impl DebugScopeInfoTestStrictAndNonSimpleParamsTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        rt::scoped!(
            ParsedScript,
            parsed = self.parse_and_serialize(c"\"use strict\"; function f(a = 1) { eval(\"\"); }".p())
        );
        let info = <DirectHandle<DebugScriptScopeInfo>>::from_handle(parsed.scope_info);
        let script = DebugScriptScope::from_index(info, 0);
        expect_eq!(
            Ptr::to(&mut script.language_mode()),
            Ptr::to(&mut LanguageMode::Strict),
            LanguageMode,
            LanguageMode,
            c"script.language_mode()",
            c"LanguageMode::kStrict",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            440
        );
        let func = script.first_child();
        assert_true!(
            func.base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"func.has_value()",
            443
        );
        expect_eq!(
            Ptr::to(&mut func.arrow_mut_2().language_mode()),
            Ptr::to(&mut LanguageMode::Strict),
            LanguageMode,
            LanguageMode,
            c"func->language_mode()",
            c"LanguageMode::kStrict",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            444
        );
        expect_false!(
            func.arrow_mut_2().has_simple_parameters(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"func->has_simple_parameters()",
            445
        );
        expect_false!(
            func.arrow_mut_2().sloppy_eval_can_extend_vars(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"func->sloppy_eval_can_extend_vars()",
            446
        );
        verify_scope_tree_parity(parsed.script_scope().cast(), script);
    }
}

pub static DEBUG_SCOPE_INFO_TEST_STRICT_AND_NON_SIMPLE_PARAMS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_debug_scope_info_test_strict_and_non_simple_params_test_test_info() {
    *DEBUG_SCOPE_INFO_TEST_STRICT_AND_NON_SIMPLE_PARAMS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DebugScopeInfoTest".p(), rt::zeroed!(allocator<i8>))).0), c"StrictAndNonSimpleParams".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 433)).0), get_type_id_debug_scope_info_test(), SuiteApiResolver::<DebugScopeInfoTest>::get_set_up_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 433), SuiteApiResolver::<DebugScopeInfoTest>::get_tear_down_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 433), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDebugScopeInfoTestStrictAndNonSimpleParamsTest>(TestFactoryImpl::<DebugScopeInfoTestStrictAndNonSimpleParamsTest>::new_debug_scope_info_test_strict_and_non_simple_params_test())).0).release().cast())
    };
}

impl DebugScopeInfoTestStrictAndNonSimpleParamsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DebugScopeInfoTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEBUG_SCOPE_INFO_TEST_STRICT_AND_NON_SIMPLE_PARAMS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DebugScopeInfoTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugScopeInfoTestStrictAndNonSimpleParamsTestVtable {
    pub destroy: unsafe fn(*mut DebugScopeInfoTestStrictAndNonSimpleParamsTest),
    pub delete: unsafe fn(*mut DebugScopeInfoTestStrictAndNonSimpleParamsTest),
    pub set_up: unsafe fn(*mut DebugScopeInfoTestStrictAndNonSimpleParamsTest),
    pub tear_down: unsafe fn(*mut DebugScopeInfoTestStrictAndNonSimpleParamsTest),
    pub test_body: unsafe fn(*mut DebugScopeInfoTestStrictAndNonSimpleParamsTest),
    pub setup: unsafe fn(*mut DebugScopeInfoTestStrictAndNonSimpleParamsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEBUG_SCOPE_INFO_TEST_STRICT_AND_NON_SIMPLE_PARAMS_TEST_VTABLE: rt::Const<(
    rt::VTable<DebugScopeInfoTestStrictAndNonSimpleParamsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DebugScopeInfoTestStrictAndNonSimpleParamsTestVtable {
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
pub struct DebugScopeInfoTestComplexScopeTypesTest {
    pub base: DebugScopeInfoTest,
}

rt::derives!(DebugScopeInfoTestComplexScopeTypesTest, base: DebugScopeInfoTest);

impl DebugScopeInfoTestComplexScopeTypesTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        rt::scoped!(
            ParsedScript,
            parsed = self.parse_and_serialize(c"class C { m() {} }\ntry { } catch (e) { }\nwith ({}) { }".p())
        );
        let info = <DirectHandle<DebugScriptScopeInfo>>::from_handle(parsed.scope_info);
        let script = DebugScriptScope::from_index(info, 0);
        verify_scope_tree_parity(parsed.script_scope().cast(), script);
    }
}

pub static DEBUG_SCOPE_INFO_TEST_COMPLEX_SCOPE_TYPES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_debug_scope_info_test_complex_scope_types_test_test_info() {
    *DEBUG_SCOPE_INFO_TEST_COMPLEX_SCOPE_TYPES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DebugScopeInfoTest".p(), rt::zeroed!(allocator<i8>))).0), c"ComplexScopeTypes".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 451)).0), get_type_id_debug_scope_info_test(), SuiteApiResolver::<DebugScopeInfoTest>::get_set_up_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 451), SuiteApiResolver::<DebugScopeInfoTest>::get_tear_down_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 451), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDebugScopeInfoTestComplexScopeTypesTest>(TestFactoryImpl::<DebugScopeInfoTestComplexScopeTypesTest>::new_debug_scope_info_test_complex_scope_types_test())).0).release().cast())
    };
}

impl DebugScopeInfoTestComplexScopeTypesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DebugScopeInfoTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEBUG_SCOPE_INFO_TEST_COMPLEX_SCOPE_TYPES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DebugScopeInfoTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugScopeInfoTestComplexScopeTypesTestVtable {
    pub destroy: unsafe fn(*mut DebugScopeInfoTestComplexScopeTypesTest),
    pub delete: unsafe fn(*mut DebugScopeInfoTestComplexScopeTypesTest),
    pub set_up: unsafe fn(*mut DebugScopeInfoTestComplexScopeTypesTest),
    pub tear_down: unsafe fn(*mut DebugScopeInfoTestComplexScopeTypesTest),
    pub test_body: unsafe fn(*mut DebugScopeInfoTestComplexScopeTypesTest),
    pub setup: unsafe fn(*mut DebugScopeInfoTestComplexScopeTypesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEBUG_SCOPE_INFO_TEST_COMPLEX_SCOPE_TYPES_TEST_VTABLE: rt::Const<(
    rt::VTable<DebugScopeInfoTestComplexScopeTypesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DebugScopeInfoTestComplexScopeTypesTestVtable {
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

/// ParserBase::new_varblock_scope() creates a DeclarationScope with BLOCK_SCOPE
/// type for a function body with non-simple parameters, so is_declaration_scope
/// cannot be derived from the scope type. The body has to declare something,
/// otherwise Scope::finalize_block_scope() drops the scope again.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugScopeInfoTestVarblockScopeIsDeclarationScopeTest {
    pub base: DebugScopeInfoTest,
}

rt::derives!(DebugScopeInfoTestVarblockScopeIsDeclarationScopeTest, base: DebugScopeInfoTest);

impl DebugScopeInfoTestVarblockScopeIsDeclarationScopeTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        rt::scoped!(
            ParsedScript,
            parsed = self.parse_and_serialize(c"function f(a = 1) { let x = 2; return a + x; }".p())
        );
        let info = <DirectHandle<DebugScriptScopeInfo>>::from_handle(parsed.scope_info);
        let script = DebugScriptScope::from_index(info, 0);
        let func = script.first_child();
        assert_true!(
            func.base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"func.has_value()",
            475
        );
        assert_true!(
            func.arrow_mut_2().is_function_scope(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"func->is_function_scope()",
            476
        );
        let varblock = func.arrow_mut_2().first_child();
        assert_true!(
            varblock.base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"varblock.has_value()",
            479
        );
        expect_eq!(
            Ptr::to(&mut varblock.arrow_mut_2().scope_type()),
            Ptr::to(&mut ScopeType::BLOCK_SCOPE),
            ScopeType,
            ScopeType,
            c"varblock->scope_type()",
            c"ScopeType::BLOCK_SCOPE",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            480
        );
        expect_true!(
            varblock.arrow_mut_2().is_block_scope(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"varblock->is_block_scope()",
            481
        );
        expect_true!(
            varblock.arrow_mut_2().is_declaration_scope(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"varblock->is_declaration_scope()",
            482
        );
        verify_scope_tree_parity(parsed.script_scope().cast(), script);
    }
}

pub static DEBUG_SCOPE_INFO_TEST_VARBLOCK_SCOPE_IS_DECLARATION_SCOPE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_debug_scope_info_test_varblock_scope_is_declaration_scope_test_test_info() {
    *DEBUG_SCOPE_INFO_TEST_VARBLOCK_SCOPE_IS_DECLARATION_SCOPE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DebugScopeInfoTest".p(), rt::zeroed!(allocator<i8>))).0), c"VarblockScopeIsDeclarationScope".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 467)).0), get_type_id_debug_scope_info_test(), SuiteApiResolver::<DebugScopeInfoTest>::get_set_up_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 467), SuiteApiResolver::<DebugScopeInfoTest>::get_tear_down_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 467), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDebugScopeInfoTestVarblockScopeIsDeclarationScopeTest>(TestFactoryImpl::<DebugScopeInfoTestVarblockScopeIsDeclarationScopeTest>::new_debug_scope_info_test_varblock_scope_is_declaration_scope_test())).0).release().cast())
    };
}

impl DebugScopeInfoTestVarblockScopeIsDeclarationScopeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DebugScopeInfoTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEBUG_SCOPE_INFO_TEST_VARBLOCK_SCOPE_IS_DECLARATION_SCOPE_TEST_VTABLE));
        // ParserBase::new_varblock_scope() creates a DeclarationScope with BLOCK_SCOPE
        // type for a function body with non-simple parameters, so is_declaration_scope
        // cannot be derived from the scope type. The body has to declare something,
        // otherwise Scope::finalize_block_scope() drops the scope again.
    }

    #[inline]
    pub unsafe fn destroy(&self) { DebugScopeInfoTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugScopeInfoTestVarblockScopeIsDeclarationScopeTestVtable {
    pub destroy: unsafe fn(*mut DebugScopeInfoTestVarblockScopeIsDeclarationScopeTest),
    pub delete: unsafe fn(*mut DebugScopeInfoTestVarblockScopeIsDeclarationScopeTest),
    pub set_up: unsafe fn(*mut DebugScopeInfoTestVarblockScopeIsDeclarationScopeTest),
    pub tear_down: unsafe fn(*mut DebugScopeInfoTestVarblockScopeIsDeclarationScopeTest),
    pub test_body: unsafe fn(*mut DebugScopeInfoTestVarblockScopeIsDeclarationScopeTest),
    pub setup:
        unsafe fn(*mut DebugScopeInfoTestVarblockScopeIsDeclarationScopeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEBUG_SCOPE_INFO_TEST_VARBLOCK_SCOPE_IS_DECLARATION_SCOPE_TEST_VTABLE: rt::Const<(
    rt::VTable<DebugScopeInfoTestVarblockScopeIsDeclarationScopeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DebugScopeInfoTestVarblockScopeIsDeclarationScopeTestVtable {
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

/// The other new_varblock_scope() call site: class static initializer blocks.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugScopeInfoTestClassStaticBlockIsDeclarationScopeTest {
    pub base: DebugScopeInfoTest,
}

rt::derives!(DebugScopeInfoTestClassStaticBlockIsDeclarationScopeTest, base: DebugScopeInfoTest);

impl DebugScopeInfoTestClassStaticBlockIsDeclarationScopeTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        rt::scoped!(ParsedScript, parsed = self.parse_and_serialize(c"class C { static { let x = 1; } }".p()));
        let info = <DirectHandle<DebugScriptScopeInfo>>::from_handle(parsed.scope_info);
        let script = DebugScriptScope::from_index(info, 0);
        let mut found_declaration_block_scope = false;
        let mut walk = DebugScopeInfoTestClassStaticBlockIsDeclarationScopeTestTestBodyClosure {
            found_declaration_block_scope: found_declaration_block_scope.p(),
        };
        walk.call(walk.p(), script.p());
        expect_true!(
            found_declaration_block_scope,
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"found_declaration_block_scope",
            506
        );
        verify_scope_tree_parity(parsed.script_scope().cast(), script);
    }
}

pub static DEBUG_SCOPE_INFO_TEST_CLASS_STATIC_BLOCK_IS_DECLARATION_SCOPE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_debug_scope_info_test_class_static_block_is_declaration_scope_test_test_info() {
    *DEBUG_SCOPE_INFO_TEST_CLASS_STATIC_BLOCK_IS_DECLARATION_SCOPE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DebugScopeInfoTest".p(), rt::zeroed!(allocator<i8>))).0), c"ClassStaticBlockIsDeclarationScope".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 488)).0), get_type_id_debug_scope_info_test(), SuiteApiResolver::<DebugScopeInfoTest>::get_set_up_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 488), SuiteApiResolver::<DebugScopeInfoTest>::get_tear_down_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 488), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDebugScopeInfoTestClassStaticBlockIsDeclarationScopeTest>(TestFactoryImpl::<DebugScopeInfoTestClassStaticBlockIsDeclarationScopeTest>::new_debug_scope_info_test_class_static_block_is_declaration_scope_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugScopeInfoTestClassStaticBlockIsDeclarationScopeTestTestBodyClosure {
    pub found_declaration_block_scope: Ptr<bool>,
}

impl DebugScopeInfoTestClassStaticBlockIsDeclarationScopeTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, self_: Ptr<Self>, current: Ptr<DebugScriptScope>) {
        if matches!(current.scope_type(), ScopeType::BLOCK_SCOPE) && current.is_declaration_scope() {
            *self.found_declaration_block_scope.m() = true;
        }
        let mut child = current.first_child();
        while child.base.has_value_2() {
            self_.call(self_, child.deref_mut());
            child = child.arrow_mut_2().next_sibling();
        }
    }
}

impl DebugScopeInfoTestClassStaticBlockIsDeclarationScopeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DebugScopeInfoTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEBUG_SCOPE_INFO_TEST_CLASS_STATIC_BLOCK_IS_DECLARATION_SCOPE_TEST_VTABLE));
        // The other new_varblock_scope() call site: class static initializer blocks.
    }

    #[inline]
    pub unsafe fn destroy(&self) { DebugScopeInfoTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugScopeInfoTestClassStaticBlockIsDeclarationScopeTestVtable {
    pub destroy: unsafe fn(*mut DebugScopeInfoTestClassStaticBlockIsDeclarationScopeTest),
    pub delete: unsafe fn(*mut DebugScopeInfoTestClassStaticBlockIsDeclarationScopeTest),
    pub set_up: unsafe fn(*mut DebugScopeInfoTestClassStaticBlockIsDeclarationScopeTest),
    pub tear_down: unsafe fn(*mut DebugScopeInfoTestClassStaticBlockIsDeclarationScopeTest),
    pub test_body: unsafe fn(*mut DebugScopeInfoTestClassStaticBlockIsDeclarationScopeTest),
    pub setup:
        unsafe fn(*mut DebugScopeInfoTestClassStaticBlockIsDeclarationScopeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEBUG_SCOPE_INFO_TEST_CLASS_STATIC_BLOCK_IS_DECLARATION_SCOPE_TEST_VTABLE: rt::Const<(
    rt::VTable<DebugScopeInfoTestClassStaticBlockIsDeclarationScopeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DebugScopeInfoTestClassStaticBlockIsDeclarationScopeTestVtable {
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

/// A varblock scope can also survive finalize_block_scope() without declaring
/// anything, via sloppy_eval_can_extend_vars().
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugScopeInfoTestVarblockScopeWithSloppyEvalTest {
    pub base: DebugScopeInfoTest,
}

rt::derives!(DebugScopeInfoTestVarblockScopeWithSloppyEvalTest, base: DebugScopeInfoTest);

impl DebugScopeInfoTestVarblockScopeWithSloppyEvalTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        rt::scoped!(ParsedScript, parsed = self.parse_and_serialize(c"function f(a = 1) { eval(''); }".p()));
        let info = <DirectHandle<DebugScriptScopeInfo>>::from_handle(parsed.scope_info);
        let script = DebugScriptScope::from_index(info, 0);
        let func = script.first_child();
        assert_true!(
            func.base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"func.has_value()",
            520
        );
        let varblock = func.arrow_mut_2().first_child();
        assert_true!(
            varblock.base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"varblock.has_value()",
            523
        );
        expect_eq!(
            Ptr::to(&mut varblock.arrow_mut_2().scope_type()),
            Ptr::to(&mut ScopeType::BLOCK_SCOPE),
            ScopeType,
            ScopeType,
            c"varblock->scope_type()",
            c"ScopeType::BLOCK_SCOPE",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            524
        );
        expect_true!(
            varblock.arrow_mut_2().is_declaration_scope(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"varblock->is_declaration_scope()",
            525
        );
        expect_true!(
            varblock.arrow_mut_2().sloppy_eval_can_extend_vars(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"varblock->sloppy_eval_can_extend_vars()",
            526
        );
        verify_scope_tree_parity(parsed.script_scope().cast(), script);
    }
}

pub static DEBUG_SCOPE_INFO_TEST_VARBLOCK_SCOPE_WITH_SLOPPY_EVAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_debug_scope_info_test_varblock_scope_with_sloppy_eval_test_test_info() {
    *DEBUG_SCOPE_INFO_TEST_VARBLOCK_SCOPE_WITH_SLOPPY_EVAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DebugScopeInfoTest".p(), rt::zeroed!(allocator<i8>))).0), c"VarblockScopeWithSloppyEval".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 513)).0), get_type_id_debug_scope_info_test(), SuiteApiResolver::<DebugScopeInfoTest>::get_set_up_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 513), SuiteApiResolver::<DebugScopeInfoTest>::get_tear_down_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 513), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDebugScopeInfoTestVarblockScopeWithSloppyEvalTest>(TestFactoryImpl::<DebugScopeInfoTestVarblockScopeWithSloppyEvalTest>::new_debug_scope_info_test_varblock_scope_with_sloppy_eval_test())).0).release().cast())
    };
}

impl DebugScopeInfoTestVarblockScopeWithSloppyEvalTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DebugScopeInfoTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEBUG_SCOPE_INFO_TEST_VARBLOCK_SCOPE_WITH_SLOPPY_EVAL_TEST_VTABLE));
        // A varblock scope can also survive finalize_block_scope() without declaring
        // anything, via sloppy_eval_can_extend_vars().
    }

    #[inline]
    pub unsafe fn destroy(&self) { DebugScopeInfoTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugScopeInfoTestVarblockScopeWithSloppyEvalTestVtable {
    pub destroy: unsafe fn(*mut DebugScopeInfoTestVarblockScopeWithSloppyEvalTest),
    pub delete: unsafe fn(*mut DebugScopeInfoTestVarblockScopeWithSloppyEvalTest),
    pub set_up: unsafe fn(*mut DebugScopeInfoTestVarblockScopeWithSloppyEvalTest),
    pub tear_down: unsafe fn(*mut DebugScopeInfoTestVarblockScopeWithSloppyEvalTest),
    pub test_body: unsafe fn(*mut DebugScopeInfoTestVarblockScopeWithSloppyEvalTest),
    pub setup: unsafe fn(*mut DebugScopeInfoTestVarblockScopeWithSloppyEvalTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEBUG_SCOPE_INFO_TEST_VARBLOCK_SCOPE_WITH_SLOPPY_EVAL_TEST_VTABLE: rt::Const<(
    rt::VTable<DebugScopeInfoTestVarblockScopeWithSloppyEvalTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DebugScopeInfoTestVarblockScopeWithSloppyEvalTestVtable {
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
pub struct DebugScopeInfoTestNeedsContextAndUniqueIdTest {
    pub base: DebugScopeInfoTest,
}

rt::derives!(DebugScopeInfoTestNeedsContextAndUniqueIdTest, base: DebugScopeInfoTest);

impl DebugScopeInfoTestNeedsContextAndUniqueIdTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        rt::scoped!(ParsedScript, parsed = self.parse_and_serialize(c"function outer() {\n  let x = 1;\n  { let y = 2; return () => x + y; }\n}\nfunction noContext() { let a = 1; return a; }".p()));
        let info = <DirectHandle<DebugScriptScopeInfo>>::from_handle(parsed.scope_info);
        let script = DebugScriptScope::from_index(info, 0);
        verify_scope_tree_parity(parsed.script_scope().cast(), script);
        // Function noContext (1)
        let no_ctx = script.first_child();
        assert_true!(
            no_ctx.base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"no_ctx.has_value()",
            546
        );
        expect_false!(
            no_ctx.arrow_mut_2().needs_context(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"no_ctx->needs_context()",
            547
        );
        expect_eq!(
            Ptr::to(&mut no_ctx.arrow_mut_2().unique_id_in_script()),
            Ptr::to(&mut -3),
            i32,
            i32,
            c"no_ctx->unique_id_in_script()",
            c"-3",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            548
        );
        // Function outer (2)
        let outer = no_ctx.arrow_mut_2().next_sibling();
        assert_true!(
            outer.base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"outer.has_value()",
            552
        );
        expect_true!(
            outer.arrow_mut_2().needs_context(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"outer->needs_context()",
            553
        );
        expect_ge_2!(
            Ptr::to(&mut outer.arrow_mut_2().unique_id_in_script()),
            Ptr::to(&mut 0),
            c"outer->unique_id_in_script()",
            c"0",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            554
        );
        // Inner block scope (3) inside outer
        let block = outer.arrow_mut_2().first_child();
        assert_true!(
            block.base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"block.has_value()",
            558
        );
        expect_true!(
            block.arrow_mut_2().needs_context(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"block->needs_context()",
            559
        );
        expect_ge_2!(
            Ptr::to(&mut block.arrow_mut_2().unique_id_in_script()),
            Ptr::to(&mut 0),
            c"block->unique_id_in_script()",
            c"0",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            560
        );
        rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_i32(c"block->unique_id_in_script()".p(), c"outer->unique_id_in_script()".p(), Ptr::to(&mut block.arrow_mut_2().unique_id_in_script()), Ptr::to(&mut outer.arrow_mut_2().unique_id_in_script())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(),
                    561,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static DEBUG_SCOPE_INFO_TEST_NEEDS_CONTEXT_AND_UNIQUE_ID_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_debug_scope_info_test_needs_context_and_unique_id_test_test_info() {
    *DEBUG_SCOPE_INFO_TEST_NEEDS_CONTEXT_AND_UNIQUE_ID_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DebugScopeInfoTest".p(), rt::zeroed!(allocator<i8>))).0), c"NeedsContextAndUniqueId".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 531)).0), get_type_id_debug_scope_info_test(), SuiteApiResolver::<DebugScopeInfoTest>::get_set_up_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 531), SuiteApiResolver::<DebugScopeInfoTest>::get_tear_down_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 531), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDebugScopeInfoTestNeedsContextAndUniqueIdTest>(TestFactoryImpl::<DebugScopeInfoTestNeedsContextAndUniqueIdTest>::new_debug_scope_info_test_needs_context_and_unique_id_test())).0).release().cast())
    };
}

impl DebugScopeInfoTestNeedsContextAndUniqueIdTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DebugScopeInfoTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEBUG_SCOPE_INFO_TEST_NEEDS_CONTEXT_AND_UNIQUE_ID_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DebugScopeInfoTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugScopeInfoTestNeedsContextAndUniqueIdTestVtable {
    pub destroy: unsafe fn(*mut DebugScopeInfoTestNeedsContextAndUniqueIdTest),
    pub delete: unsafe fn(*mut DebugScopeInfoTestNeedsContextAndUniqueIdTest),
    pub set_up: unsafe fn(*mut DebugScopeInfoTestNeedsContextAndUniqueIdTest),
    pub tear_down: unsafe fn(*mut DebugScopeInfoTestNeedsContextAndUniqueIdTest),
    pub test_body: unsafe fn(*mut DebugScopeInfoTestNeedsContextAndUniqueIdTest),
    pub setup: unsafe fn(*mut DebugScopeInfoTestNeedsContextAndUniqueIdTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEBUG_SCOPE_INFO_TEST_NEEDS_CONTEXT_AND_UNIQUE_ID_TEST_VTABLE: rt::Const<(
    rt::VTable<DebugScopeInfoTestNeedsContextAndUniqueIdTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DebugScopeInfoTestNeedsContextAndUniqueIdTestVtable {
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
pub struct DebugScopeInfoTestReceiverAllocationInfoTest {
    pub base: DebugScopeInfoTest,
}

rt::derives!(DebugScopeInfoTestReceiverAllocationInfoTest, base: DebugScopeInfoTest);

impl DebugScopeInfoTestReceiverAllocationInfoTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        rt::scoped!(ParsedScript, parsed = self.parse_and_serialize(c"function withThisContext() { return () => this; }\nfunction normalFunc() { return 1; }\nconst arrow = () => 42;".p()));
        let info = <DirectHandle<DebugScriptScopeInfo>>::from_handle(parsed.scope_info);
        let script = DebugScriptScope::from_index(info, 0);
        verify_scope_tree_parity(parsed.script_scope().cast(), script);
        // Arrow function (1)
        let arrow_scope = script.first_child();
        assert_true!(
            arrow_scope.base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"arrow_scope.has_value()",
            577
        );
        expect_false!(
            arrow_scope.arrow_mut_2().has_this_declaration(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"arrow_scope->has_this_declaration()",
            578
        );
        expect_eq!(Ptr::to(&mut arrow_scope.arrow_mut_2().receiver_info()), Ptr::to(&mut pair::<VariableAllocationInfo, i32>::with_u1(VariableAllocationInfo::NONE, -1)), pair<VariableAllocationInfo, i32>, pair<VariableAllocationInfo, i32>, c"arrow_scope->receiver_info()", c"(std::pair{VariableAllocationInfo::NONE, -1})", c"../../test/unittests/debug/debug-scope-info-unittest.cc", 580);
        // normalFunc (2)
        let normal_scope = arrow_scope.arrow_mut_2().next_sibling();
        assert_true!(
            normal_scope.base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"normal_scope.has_value()",
            584
        );
        expect_true!(
            normal_scope.arrow_mut_2().has_this_declaration(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"normal_scope->has_this_declaration()",
            585
        );
        expect_eq!(Ptr::to(&mut normal_scope.arrow_mut_2().receiver_info()), Ptr::to(&mut pair::<VariableAllocationInfo, i32>::with_u1(VariableAllocationInfo::STACK, -1)), pair<VariableAllocationInfo, i32>, pair<VariableAllocationInfo, i32>, c"normal_scope->receiver_info()", c"(std::pair{VariableAllocationInfo::STACK, -1})", c"../../test/unittests/debug/debug-scope-info-unittest.cc", 587);
        // withThisContext (3)
        let with_this = normal_scope.arrow_mut_2().next_sibling();
        assert_true!(
            with_this.base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"with_this.has_value()",
            591
        );
        expect_true!(
            with_this.arrow_mut_2().has_this_declaration(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"with_this->has_this_declaration()",
            592
        );
        let pair { first: this_loc, second: this_idx } = with_this.arrow_mut_2().receiver_info();
        expect_eq!(
            this_loc.p(),
            Ptr::to(&mut VariableAllocationInfo::CONTEXT),
            VariableAllocationInfo,
            VariableAllocationInfo,
            c"this_loc",
            c"VariableAllocationInfo::CONTEXT",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            594
        );
        expect_ge_4!(
            this_idx.p(),
            Ptr::to(&mut 0),
            c"this_idx",
            c"0",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            595
        );
    }
}

pub static DEBUG_SCOPE_INFO_TEST_RECEIVER_ALLOCATION_INFO_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_debug_scope_info_test_receiver_allocation_info_test_test_info() {
    *DEBUG_SCOPE_INFO_TEST_RECEIVER_ALLOCATION_INFO_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DebugScopeInfoTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReceiverAllocationInfo".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 564)).0), get_type_id_debug_scope_info_test(), SuiteApiResolver::<DebugScopeInfoTest>::get_set_up_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 564), SuiteApiResolver::<DebugScopeInfoTest>::get_tear_down_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 564), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDebugScopeInfoTestReceiverAllocationInfoTest>(TestFactoryImpl::<DebugScopeInfoTestReceiverAllocationInfoTest>::new_debug_scope_info_test_receiver_allocation_info_test())).0).release().cast())
    };
}

impl DebugScopeInfoTestReceiverAllocationInfoTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DebugScopeInfoTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEBUG_SCOPE_INFO_TEST_RECEIVER_ALLOCATION_INFO_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DebugScopeInfoTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugScopeInfoTestReceiverAllocationInfoTestVtable {
    pub destroy: unsafe fn(*mut DebugScopeInfoTestReceiverAllocationInfoTest),
    pub delete: unsafe fn(*mut DebugScopeInfoTestReceiverAllocationInfoTest),
    pub set_up: unsafe fn(*mut DebugScopeInfoTestReceiverAllocationInfoTest),
    pub tear_down: unsafe fn(*mut DebugScopeInfoTestReceiverAllocationInfoTest),
    pub test_body: unsafe fn(*mut DebugScopeInfoTestReceiverAllocationInfoTest),
    pub setup: unsafe fn(*mut DebugScopeInfoTestReceiverAllocationInfoTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEBUG_SCOPE_INFO_TEST_RECEIVER_ALLOCATION_INFO_TEST_VTABLE: rt::Const<(
    rt::VTable<DebugScopeInfoTestReceiverAllocationInfoTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DebugScopeInfoTestReceiverAllocationInfoTestVtable {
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
pub struct DebugScopeInfoTestArgumentsAllocationInfoTest {
    pub base: DebugScopeInfoTest,
}

rt::derives!(DebugScopeInfoTestArgumentsAllocationInfoTest, base: DebugScopeInfoTest);

impl DebugScopeInfoTestArgumentsAllocationInfoTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        rt::scoped!(ParsedScript, parsed = self.parse_and_serialize(c"function withArgsContext() { return () => arguments[0]; }\nfunction withArgsStack() { return arguments[0]; }\nfunction noArgs() { return 1; }\nconst arrow = () => 42;".p()));
        let info = <DirectHandle<DebugScriptScopeInfo>>::from_handle(parsed.scope_info);
        let script = DebugScriptScope::from_index(info, 0);
        verify_scope_tree_parity(parsed.script_scope().cast(), script);
        // Arrow function (1)
        let arrow_scope = script.first_child();
        assert_true!(
            arrow_scope.base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"arrow_scope.has_value()",
            612
        );
        expect_false!(
            arrow_scope.arrow_mut_2().has_arguments(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"arrow_scope->has_arguments()",
            613
        );
        expect_eq!(Ptr::to(&mut arrow_scope.arrow_mut_2().arguments_info()), Ptr::to(&mut pair::<VariableAllocationInfo, i32>::with_u1(VariableAllocationInfo::NONE, -1)), pair<VariableAllocationInfo, i32>, pair<VariableAllocationInfo, i32>, c"arrow_scope->arguments_info()", c"(std::pair{VariableAllocationInfo::NONE, -1})", c"../../test/unittests/debug/debug-scope-info-unittest.cc", 615);
        // noArgs (2)
        let no_args = arrow_scope.arrow_mut_2().next_sibling();
        assert_true!(
            no_args.base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"no_args.has_value()",
            619
        );
        expect_false!(
            no_args.arrow_mut_2().has_arguments(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"no_args->has_arguments()",
            620
        );
        expect_eq!(Ptr::to(&mut no_args.arrow_mut_2().arguments_info()), Ptr::to(&mut pair::<VariableAllocationInfo, i32>::with_u1(VariableAllocationInfo::NONE, -1)), pair<VariableAllocationInfo, i32>, pair<VariableAllocationInfo, i32>, c"no_args->arguments_info()", c"(std::pair{VariableAllocationInfo::NONE, -1})", c"../../test/unittests/debug/debug-scope-info-unittest.cc", 622);
        // withArgsStack (3)
        let with_args_stack = no_args.arrow_mut_2().next_sibling();
        assert_true!(
            with_args_stack.base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"with_args_stack.has_value()",
            626
        );
        expect_true!(
            with_args_stack.arrow_mut_2().has_arguments(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"with_args_stack->has_arguments()",
            627
        );
        let pair { first: stack_loc, second: stack_idx } = with_args_stack.arrow_mut_2().arguments_info();
        expect_eq!(
            stack_loc.p(),
            Ptr::to(&mut VariableAllocationInfo::STACK),
            VariableAllocationInfo,
            VariableAllocationInfo,
            c"stack_loc",
            c"VariableAllocationInfo::STACK",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            629
        );
        expect_ge_2!(
            stack_idx.p(),
            Ptr::to(&mut 0),
            c"stack_idx",
            c"0",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            630
        );
        // withArgsContext (4)
        let with_args_context = with_args_stack.arrow_mut_2().next_sibling();
        assert_true!(
            with_args_context.base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"with_args_context.has_value()",
            634
        );
        expect_true!(
            with_args_context.arrow_mut_2().has_arguments(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"with_args_context->has_arguments()",
            635
        );
        let pair { first: ctx_loc, second: ctx_idx } = with_args_context.arrow_mut_2().arguments_info();
        expect_eq!(
            ctx_loc.p(),
            Ptr::to(&mut VariableAllocationInfo::CONTEXT),
            VariableAllocationInfo,
            VariableAllocationInfo,
            c"ctx_loc",
            c"VariableAllocationInfo::CONTEXT",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            637
        );
        expect_ge_4!(
            ctx_idx.p(),
            Ptr::to(&mut 0),
            c"ctx_idx",
            c"0",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            638
        );
    }
}

pub static DEBUG_SCOPE_INFO_TEST_ARGUMENTS_ALLOCATION_INFO_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_debug_scope_info_test_arguments_allocation_info_test_test_info() {
    *DEBUG_SCOPE_INFO_TEST_ARGUMENTS_ALLOCATION_INFO_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DebugScopeInfoTest".p(), rt::zeroed!(allocator<i8>))).0), c"ArgumentsAllocationInfo".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 598)).0), get_type_id_debug_scope_info_test(), SuiteApiResolver::<DebugScopeInfoTest>::get_set_up_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 598), SuiteApiResolver::<DebugScopeInfoTest>::get_tear_down_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 598), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDebugScopeInfoTestArgumentsAllocationInfoTest>(TestFactoryImpl::<DebugScopeInfoTestArgumentsAllocationInfoTest>::new_debug_scope_info_test_arguments_allocation_info_test())).0).release().cast())
    };
}

impl DebugScopeInfoTestArgumentsAllocationInfoTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DebugScopeInfoTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEBUG_SCOPE_INFO_TEST_ARGUMENTS_ALLOCATION_INFO_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DebugScopeInfoTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugScopeInfoTestArgumentsAllocationInfoTestVtable {
    pub destroy: unsafe fn(*mut DebugScopeInfoTestArgumentsAllocationInfoTest),
    pub delete: unsafe fn(*mut DebugScopeInfoTestArgumentsAllocationInfoTest),
    pub set_up: unsafe fn(*mut DebugScopeInfoTestArgumentsAllocationInfoTest),
    pub tear_down: unsafe fn(*mut DebugScopeInfoTestArgumentsAllocationInfoTest),
    pub test_body: unsafe fn(*mut DebugScopeInfoTestArgumentsAllocationInfoTest),
    pub setup: unsafe fn(*mut DebugScopeInfoTestArgumentsAllocationInfoTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEBUG_SCOPE_INFO_TEST_ARGUMENTS_ALLOCATION_INFO_TEST_VTABLE: rt::Const<(
    rt::VTable<DebugScopeInfoTestArgumentsAllocationInfoTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DebugScopeInfoTestArgumentsAllocationInfoTestVtable {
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
pub struct DebugScopeInfoTestFunctionVariableInfoTest {
    pub base: DebugScopeInfoTest,
}

rt::derives!(DebugScopeInfoTestFunctionVariableInfoTest, base: DebugScopeInfoTest);

impl DebugScopeInfoTestFunctionVariableInfoTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        rt::scoped!(ParsedScript, parsed = self.parse_and_serialize(c"const withFuncContext = function f1() { return () => f1; };\nconst withFuncStack = function f2() { return f2; };\nconst withFuncDup = function f1() { return f1; };\nconst unusedName = function f3() { return 1; };\nfunction normalDecl() { return 1; }".p()));
        let info = <DirectHandle<DebugScriptScopeInfo>>::from_handle(parsed.scope_info);
        expect_true!(
            is_fixed_array_heap_object(info.string_table().base),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"IsFixedArray(info->string_table())",
            650
        );
        expect_eq_3!(
            Ptr::to(&mut info.string_table().length()).value_move(),
            Ptr::to(&mut 11),
            c"info->string_table()->length().value()",
            c"11u",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            651
        );
        let script = DebugScriptScope::from_index(info, 0);
        verify_scope_tree_parity(parsed.script_scope().cast(), script);
        // normalDecl (1)
        let normal_decl = script.first_child();
        assert_true!(
            normal_decl.base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"normal_decl.has_value()",
            658
        );
        expect_false!(
            normal_decl.arrow_mut_2().has_function_variable(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"normal_decl->has_function_variable()",
            659
        );
        expect_eq!(Ptr::to(&mut normal_decl.arrow_mut_2().function_variable_info()), Ptr::to(&mut pair::<VariableAllocationInfo, i32>::with_u1(VariableAllocationInfo::NONE, -1)), pair<VariableAllocationInfo, i32>, pair<VariableAllocationInfo, i32>, c"normal_decl->function_variable_info()", c"(std::pair{VariableAllocationInfo::NONE, -1})", c"../../test/unittests/debug/debug-scope-info-unittest.cc", 661);
        expect_true!(
            normal_decl.arrow_mut_2().function_variable_name().base.is_null(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"normal_decl->function_variable_name().is_null()",
            662
        );
        // unusedName (2)
        let unused_name = normal_decl.arrow_mut_2().next_sibling();
        assert_true!(
            unused_name.base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"unused_name.has_value()",
            666
        );
        expect_false!(
            unused_name.arrow_mut_2().has_function_variable(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"unused_name->has_function_variable()",
            667
        );
        expect_eq!(Ptr::to(&mut unused_name.arrow_mut_2().function_variable_info()), Ptr::to(&mut pair::<VariableAllocationInfo, i32>::with_u1(VariableAllocationInfo::NONE, -1)), pair<VariableAllocationInfo, i32>, pair<VariableAllocationInfo, i32>, c"unused_name->function_variable_info()", c"(std::pair{VariableAllocationInfo::NONE, -1})", c"../../test/unittests/debug/debug-scope-info-unittest.cc", 669);
        expect_true!(
            unused_name.arrow_mut_2().function_variable_name().base.is_null(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"unused_name->function_variable_name().is_null()",
            670
        );
        // withFuncDup (3)
        let with_func_dup = unused_name.arrow_mut_2().next_sibling();
        assert_true!(
            with_func_dup.base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"with_func_dup.has_value()",
            674
        );
        expect_true!(
            with_func_dup.arrow_mut_2().has_function_variable(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"with_func_dup->has_function_variable()",
            675
        );
        let pair { first: dup_loc, second: dup_idx } = with_func_dup.arrow_mut_2().function_variable_info();
        expect_eq!(
            dup_loc.p(),
            Ptr::to(&mut VariableAllocationInfo::STACK),
            VariableAllocationInfo,
            VariableAllocationInfo,
            c"dup_loc",
            c"VariableAllocationInfo::STACK",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            677
        );
        expect_ge_2!(
            dup_idx.p(),
            Ptr::to(&mut 0),
            c"dup_idx",
            c"0",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            678
        );
        expect_true!(with_func_dup.arrow_mut_2().function_variable_name().equals(self.isolate().factory().new_string_from_ascii_checked(c"f1".p(), AllocationType::Young).deref()), c"../../test/unittests/debug/debug-scope-info-unittest.cc", c"with_func_dup->function_variable_name()->Equals( *isolate()->factory()->NewStringFromAsciiChecked(\"f1\"))", 680);
        // withFuncStack (4)
        let with_func_stack = with_func_dup.arrow_mut_2().next_sibling();
        assert_true!(
            with_func_stack.base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"with_func_stack.has_value()",
            684
        );
        expect_true!(
            with_func_stack.arrow_mut_2().has_function_variable(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"with_func_stack->has_function_variable()",
            685
        );
        let pair { first: stack_loc, second: stack_idx } = with_func_stack.arrow_mut_2().function_variable_info();
        expect_eq!(
            stack_loc.p(),
            Ptr::to(&mut VariableAllocationInfo::STACK),
            VariableAllocationInfo,
            VariableAllocationInfo,
            c"stack_loc",
            c"VariableAllocationInfo::STACK",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            687
        );
        expect_ge_2!(
            stack_idx.p(),
            Ptr::to(&mut 0),
            c"stack_idx",
            c"0",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            688
        );
        expect_true!(with_func_stack.arrow_mut_2().function_variable_name().equals(self.isolate().factory().new_string_from_ascii_checked(c"f2".p(), AllocationType::Young).deref()), c"../../test/unittests/debug/debug-scope-info-unittest.cc", c"with_func_stack->function_variable_name()->Equals( *isolate()->factory()->NewStringFromAsciiChecked(\"f2\"))", 690);
        // withFuncContext (5)
        let with_func_context = with_func_stack.arrow_mut_2().next_sibling();
        assert_true!(
            with_func_context.base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"with_func_context.has_value()",
            694
        );
        expect_true!(
            with_func_context.arrow_mut_2().has_function_variable(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"with_func_context->has_function_variable()",
            695
        );
        let pair { first: ctx_loc, second: ctx_idx } = with_func_context.arrow_mut_2().function_variable_info();
        expect_eq!(
            ctx_loc.p(),
            Ptr::to(&mut VariableAllocationInfo::CONTEXT),
            VariableAllocationInfo,
            VariableAllocationInfo,
            c"ctx_loc",
            c"VariableAllocationInfo::CONTEXT",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            697
        );
        expect_ge_2!(
            ctx_idx.p(),
            Ptr::to(&mut 0),
            c"ctx_idx",
            c"0",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            698
        );
        expect_true!(with_func_context.arrow_mut_2().function_variable_name().equals(self.isolate().factory().new_string_from_ascii_checked(c"f1".p(), AllocationType::Young).deref()), c"../../test/unittests/debug/debug-scope-info-unittest.cc", c"with_func_context->function_variable_name()->Equals( *isolate()->factory()->NewStringFromAsciiChecked(\"f1\"))", 700);
        expect_eq_2!(
            Ptr::to(&mut with_func_context.arrow_mut_2().function_variable_name()),
            Ptr::to(&mut with_func_dup.arrow_mut_2().function_variable_name()),
            Tagged<InternalizedString>,
            Tagged<InternalizedString>,
            c"with_func_context->function_variable_name()",
            c"with_func_dup->function_variable_name()",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            702
        );
    }
}

pub static DEBUG_SCOPE_INFO_TEST_FUNCTION_VARIABLE_INFO_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_debug_scope_info_test_function_variable_info_test_test_info() {
    *DEBUG_SCOPE_INFO_TEST_FUNCTION_VARIABLE_INFO_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DebugScopeInfoTest".p(), rt::zeroed!(allocator<i8>))).0), c"FunctionVariableInfo".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 641)).0), get_type_id_debug_scope_info_test(), SuiteApiResolver::<DebugScopeInfoTest>::get_set_up_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 641), SuiteApiResolver::<DebugScopeInfoTest>::get_tear_down_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 641), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDebugScopeInfoTestFunctionVariableInfoTest>(TestFactoryImpl::<DebugScopeInfoTestFunctionVariableInfoTest>::new_debug_scope_info_test_function_variable_info_test())).0).release().cast())
    };
}

impl DebugScopeInfoTestFunctionVariableInfoTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DebugScopeInfoTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEBUG_SCOPE_INFO_TEST_FUNCTION_VARIABLE_INFO_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DebugScopeInfoTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugScopeInfoTestFunctionVariableInfoTestVtable {
    pub destroy: unsafe fn(*mut DebugScopeInfoTestFunctionVariableInfoTest),
    pub delete: unsafe fn(*mut DebugScopeInfoTestFunctionVariableInfoTest),
    pub set_up: unsafe fn(*mut DebugScopeInfoTestFunctionVariableInfoTest),
    pub tear_down: unsafe fn(*mut DebugScopeInfoTestFunctionVariableInfoTest),
    pub test_body: unsafe fn(*mut DebugScopeInfoTestFunctionVariableInfoTest),
    pub setup: unsafe fn(*mut DebugScopeInfoTestFunctionVariableInfoTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEBUG_SCOPE_INFO_TEST_FUNCTION_VARIABLE_INFO_TEST_VTABLE: rt::Const<(
    rt::VTable<DebugScopeInfoTestFunctionVariableInfoTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DebugScopeInfoTestFunctionVariableInfoTestVtable {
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
pub struct DebugScopeInfoTestScopeVariablesTest {
    pub base: DebugScopeInfoTest,
}

rt::derives!(DebugScopeInfoTestScopeVariablesTest, base: DebugScopeInfoTest);

impl DebugScopeInfoTestScopeVariablesTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        rt::scoped!(ParsedScript, parsed = self.parse_and_serialize(c"let x = 1;\nconst y = 2;\nvar z = 3;\nfunction foo(param1, param2) {\n  let inner = () => x + param1;\n  { let blockVar = 4; }\n}".p()));
        let info = <DirectHandle<DebugScriptScopeInfo>>::from_handle(parsed.scope_info);
        let script = DebugScriptScope::from_index(info, 0);
        verify_scope_tree_parity(parsed.script_scope().cast(), script);
        expect_ge_2!(
            Ptr::to(&mut script.variable_count()),
            Ptr::to(&mut 4),
            c"script.variable_count()",
            c"4",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            719
        );
        let mut found_x = false;
        let mut found_y = false;
        let mut found_z = false;
        let mut found_foo = false;
        let mut i: i32 = 0;
        while i < script.variable_count() {
            let var = script.variable(i);
            if !var.name.base.is_null() {
                if var.name.equals(
                    self.isolate().factory().new_string_from_ascii_checked(c"x".p(), AllocationType::Young).deref(),
                ) {
                    found_x = true;
                    expect_eq_2!(
                        var.mode.p(),
                        Ptr::to(&mut VariableMode::Let),
                        VariableMode,
                        VariableMode,
                        c"var.mode",
                        c"VariableMode::kLet",
                        c"../../test/unittests/debug/debug-scope-info-unittest.cc",
                        727
                    );
                } else if var.name.equals(
                    self.isolate().factory().new_string_from_ascii_checked(c"y".p(), AllocationType::Young).deref(),
                ) {
                    found_y = true;
                    expect_eq_2!(
                        var.mode.p(),
                        Ptr::to(&mut VariableMode::Const),
                        VariableMode,
                        VariableMode,
                        c"var.mode",
                        c"VariableMode::kConst",
                        c"../../test/unittests/debug/debug-scope-info-unittest.cc",
                        731
                    );
                } else if var.name.equals(
                    self.isolate().factory().new_string_from_ascii_checked(c"z".p(), AllocationType::Young).deref(),
                ) {
                    found_z = true;
                    expect_eq_2!(
                        var.mode.p(),
                        Ptr::to(&mut VariableMode::Var),
                        VariableMode,
                        VariableMode,
                        c"var.mode",
                        c"VariableMode::kVar",
                        c"../../test/unittests/debug/debug-scope-info-unittest.cc",
                        735
                    );
                } else if var.name.equals(
                    self.isolate().factory().new_string_from_ascii_checked(c"foo".p(), AllocationType::Young).deref(),
                ) {
                    found_foo = true;
                }
            }
            i += 1;
        }
        expect_true!(found_x, c"../../test/unittests/debug/debug-scope-info-unittest.cc", c"found_x", 742);
        expect_true!(found_y, c"../../test/unittests/debug/debug-scope-info-unittest.cc", c"found_y", 743);
        expect_true!(found_z, c"../../test/unittests/debug/debug-scope-info-unittest.cc", c"found_z", 744);
        expect_true!(found_foo, c"../../test/unittests/debug/debug-scope-info-unittest.cc", c"found_foo", 745);
        // foo function scope
        let foo_scope = script.first_child();
        assert_true!(
            foo_scope.base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"foo_scope.has_value()",
            749
        );
        expect_ge_2!(
            Ptr::to(&mut foo_scope.arrow_mut_2().variable_count()),
            Ptr::to(&mut 3),
            c"foo_scope->variable_count()",
            c"3",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            750
        );
        let mut found_param1 = false;
        let mut found_param2 = false;
        let mut found_inner = false;
        let mut i: i32 = 0;
        while i < foo_scope.arrow_mut_2().variable_count() {
            let var = foo_scope.arrow_mut_2().variable(i);
            if !var.name.base.is_null() {
                if var.name.equals(
                    self.isolate()
                        .factory()
                        .new_string_from_ascii_checked(c"param1".p(), AllocationType::Young)
                        .deref(),
                ) {
                    found_param1 = true;
                    expect_eq_2!(
                        var.location.p(),
                        Ptr::to(&mut VariableLocation::CONTEXT),
                        VariableLocation,
                        VariableLocation,
                        c"var.location",
                        c"VariableLocation::CONTEXT",
                        c"../../test/unittests/debug/debug-scope-info-unittest.cc",
                        758
                    );
                } else if var.name.equals(
                    self.isolate()
                        .factory()
                        .new_string_from_ascii_checked(c"param2".p(), AllocationType::Young)
                        .deref(),
                ) {
                    found_param2 = true;
                    expect_eq_2!(
                        var.location.p(),
                        Ptr::to(&mut VariableLocation::PARAMETER),
                        VariableLocation,
                        VariableLocation,
                        c"var.location",
                        c"VariableLocation::PARAMETER",
                        c"../../test/unittests/debug/debug-scope-info-unittest.cc",
                        763
                    );
                } else if var.name.equals(
                    self.isolate().factory().new_string_from_ascii_checked(c"inner".p(), AllocationType::Young).deref(),
                ) {
                    found_inner = true;
                    expect_eq_2!(
                        var.mode.p(),
                        Ptr::to(&mut VariableMode::Let),
                        VariableMode,
                        VariableMode,
                        c"var.mode",
                        c"VariableMode::kLet",
                        c"../../test/unittests/debug/debug-scope-info-unittest.cc",
                        768
                    );
                }
            }
            i += 1;
        }
        expect_true!(found_param1, c"../../test/unittests/debug/debug-scope-info-unittest.cc", c"found_param1", 772);
        expect_true!(found_param2, c"../../test/unittests/debug/debug-scope-info-unittest.cc", c"found_param2", 773);
        expect_true_2!(found_inner, c"../../test/unittests/debug/debug-scope-info-unittest.cc", c"found_inner", 774);
    }
}

pub static DEBUG_SCOPE_INFO_TEST_SCOPE_VARIABLES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_debug_scope_info_test_scope_variables_test_test_info() {
    *DEBUG_SCOPE_INFO_TEST_SCOPE_VARIABLES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DebugScopeInfoTest".p(), rt::zeroed!(allocator<i8>))).0), c"ScopeVariables".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 705)).0), get_type_id_debug_scope_info_test(), SuiteApiResolver::<DebugScopeInfoTest>::get_set_up_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 705), SuiteApiResolver::<DebugScopeInfoTest>::get_tear_down_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 705), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDebugScopeInfoTestScopeVariablesTest>(TestFactoryImpl::<DebugScopeInfoTestScopeVariablesTest>::new_debug_scope_info_test_scope_variables_test())).0).release().cast())
    };
}

impl DebugScopeInfoTestScopeVariablesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DebugScopeInfoTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEBUG_SCOPE_INFO_TEST_SCOPE_VARIABLES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DebugScopeInfoTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugScopeInfoTestScopeVariablesTestVtable {
    pub destroy: unsafe fn(*mut DebugScopeInfoTestScopeVariablesTest),
    pub delete: unsafe fn(*mut DebugScopeInfoTestScopeVariablesTest),
    pub set_up: unsafe fn(*mut DebugScopeInfoTestScopeVariablesTest),
    pub tear_down: unsafe fn(*mut DebugScopeInfoTestScopeVariablesTest),
    pub test_body: unsafe fn(*mut DebugScopeInfoTestScopeVariablesTest),
    pub setup: unsafe fn(*mut DebugScopeInfoTestScopeVariablesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEBUG_SCOPE_INFO_TEST_SCOPE_VARIABLES_TEST_VTABLE: rt::Const<(
    rt::VTable<DebugScopeInfoTestScopeVariablesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DebugScopeInfoTestScopeVariablesTestVtable {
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
pub struct DebugScopeInfoTestSyntheticAndReceiverVariablesTest {
    pub base: DebugScopeInfoTest,
}

rt::derives!(DebugScopeInfoTestSyntheticAndReceiverVariablesTest, base: DebugScopeInfoTest);

impl DebugScopeInfoTestSyntheticAndReceiverVariablesTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        rt::scoped!(ParsedScript, parsed = self.parse_and_serialize(c"let normalVar = 1;\nfunction normalFunc(param) { return this; }\nfunction withThisContext() { return () => this; }\nconst arrowFunc = () => 42;\nfunction* gen() { yield 1; }\nclass C { #priv() {} }".p()));
        let info = <DirectHandle<DebugScriptScopeInfo>>::from_handle(parsed.scope_info);
        let script = DebugScriptScope::from_index(info, 0);
        verify_scope_tree_parity(parsed.script_scope().cast(), script);
        // Verify normal script variable is neither synthetic nor receiver.
        let mut found_normal_var = false;
        let mut i: i32 = 0;
        while i < script.variable_count() {
            let var = script.variable(i);
            if !var.name.base.is_null()
                && var.name.equals(
                    self.isolate()
                        .factory()
                        .new_string_from_ascii_checked(c"normalVar".p(), AllocationType::Young)
                        .deref(),
                )
            {
                found_normal_var = true;
                expect_false!(
                    var.is_synthetic,
                    c"../../test/unittests/debug/debug-scope-info-unittest.cc",
                    c"var.is_synthetic",
                    798
                );
                expect_false_2!(
                    var.is_receiver,
                    c"../../test/unittests/debug/debug-scope-info-unittest.cc",
                    c"var.is_receiver",
                    799
                );
            }
            i += 1;
        }
        expect_true!(
            found_normal_var,
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"found_normal_var",
            802
        );
        let mut found_normal_this = false;
        let mut found_param = false;
        let mut found_context_this = false;
        let mut arrow_has_receiver = false;
        let mut found_generator_obj = false;
        let mut found_private_member = false;
        let mut inspect_scope = DebugScopeInfoTestSyntheticAndReceiverVariablesTestTestBodyClosure {
            this_: self.p(),
            found_normal_this: found_normal_this.p(),
            found_context_this: found_context_this.p(),
            found_param: found_param.p(),
            found_generator_obj: found_generator_obj.p(),
            found_private_member: found_private_member.p(),
            arrow_has_receiver: arrow_has_receiver.p(),
        };
        inspect_scope.call(inspect_scope.p(), script.p());
        expect_true!(
            found_normal_this,
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"found_normal_this",
            869
        );
        expect_true!(found_param, c"../../test/unittests/debug/debug-scope-info-unittest.cc", c"found_param", 870);
        expect_true!(
            found_context_this,
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"found_context_this",
            871
        );
        expect_false!(
            arrow_has_receiver,
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"arrow_has_receiver",
            872
        );
        expect_true!(
            found_generator_obj,
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"found_generator_obj",
            873
        );
        expect_true_2!(
            found_private_member,
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"found_private_member",
            874
        );
    }
}

pub static DEBUG_SCOPE_INFO_TEST_SYNTHETIC_AND_RECEIVER_VARIABLES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_debug_scope_info_test_synthetic_and_receiver_variables_test_test_info() {
    *DEBUG_SCOPE_INFO_TEST_SYNTHETIC_AND_RECEIVER_VARIABLES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DebugScopeInfoTest".p(), rt::zeroed!(allocator<i8>))).0), c"SyntheticAndReceiverVariables".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 777)).0), get_type_id_debug_scope_info_test(), SuiteApiResolver::<DebugScopeInfoTest>::get_set_up_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 777), SuiteApiResolver::<DebugScopeInfoTest>::get_tear_down_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 777), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDebugScopeInfoTestSyntheticAndReceiverVariablesTest>(TestFactoryImpl::<DebugScopeInfoTestSyntheticAndReceiverVariablesTest>::new_debug_scope_info_test_synthetic_and_receiver_variables_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugScopeInfoTestSyntheticAndReceiverVariablesTestTestBodyClosure {
    pub this_: Ptr<DebugScopeInfoTestSyntheticAndReceiverVariablesTest>,
    pub found_normal_this: Ptr<bool>,
    pub found_context_this: Ptr<bool>,
    pub found_param: Ptr<bool>,
    pub found_generator_obj: Ptr<bool>,
    pub found_private_member: Ptr<bool>,
    pub arrow_has_receiver: Ptr<bool>,
}

impl DebugScopeInfoTestSyntheticAndReceiverVariablesTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, self_: Ptr<Self>, current: Ptr<DebugScriptScope>) {
        let mut i: i32 = 0;
        while i < current.variable_count() {
            'next: {
                let var = current.variable(i);
                if var.name.base.is_null() {
                    break 'next;
                }
                if var.name.equals(Tagged::from_tagged(self.this_.isolate().factory().this_string().deref())) {
                    expect_true!(
                        var.is_synthetic,
                        c"../../test/unittests/debug/debug-scope-info-unittest.cc",
                        c"var.is_synthetic",
                        818
                    );
                    if var.is_receiver {
                        expect_eq!(
                            var.location.p(),
                            Ptr::to(&mut VariableLocation::PARAMETER),
                            VariableLocation,
                            VariableLocation,
                            c"var.location",
                            c"VariableLocation::PARAMETER",
                            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
                            820
                        );
                        expect_eq!(
                            var.index.p(),
                            Ptr::to(&mut -1),
                            i32,
                            i32,
                            c"var.index",
                            c"-1",
                            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
                            821
                        );
                        *self.found_normal_this.m() = true;
                    } else if matches!(var.location, VariableLocation::CONTEXT) {
                        expect_ge_2!(
                            var.index.p(),
                            Ptr::to(&mut 0),
                            c"var.index",
                            c"0",
                            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
                            824
                        );
                        *self.found_context_this.m() = true;
                    }
                }
                if var.name.equals(
                    self.this_
                        .isolate()
                        .factory()
                        .new_string_from_ascii_checked(c"param".p(), AllocationType::Young)
                        .deref(),
                ) {
                    *self.found_param.m() = true;
                    expect_false!(
                        var.is_synthetic,
                        c"../../test/unittests/debug/debug-scope-info-unittest.cc",
                        c"var.is_synthetic",
                        832
                    );
                    expect_false_2!(
                        var.is_receiver,
                        c"../../test/unittests/debug/debug-scope-info-unittest.cc",
                        c"var.is_receiver",
                        833
                    );
                }
                if var.name.equals(
                    self.this_
                        .isolate()
                        .factory()
                        .new_string_from_ascii_checked(c".generator_object".p(), AllocationType::Young)
                        .deref(),
                ) {
                    *self.found_generator_obj.m() = true;
                    expect_true!(
                        var.is_synthetic,
                        c"../../test/unittests/debug/debug-scope-info-unittest.cc",
                        c"var.is_synthetic",
                        839
                    );
                    expect_false_2!(
                        var.is_receiver,
                        c"../../test/unittests/debug/debug-scope-info-unittest.cc",
                        c"var.is_receiver",
                        840
                    );
                }
                if var.name.length() > 0 && (var.name.get(0) == b'#' as u16 || var.name.get(0) == b'.' as u16) {
                    expect_true!(
                        var.is_synthetic,
                        c"../../test/unittests/debug/debug-scope-info-unittest.cc",
                        c"var.is_synthetic",
                        845
                    );
                    expect_false!(
                        var.is_receiver,
                        c"../../test/unittests/debug/debug-scope-info-unittest.cc",
                        c"var.is_receiver",
                        846
                    );
                    if var.name.get(0) == b'#' as u16 {
                        *self.found_private_member.m() = true;
                    }
                }
            }
            i += 1;
        }
        if current.is_arrow_scope() {
            let mut i: i32 = 0;
            while i < current.variable_count() {
                if current.variable(i).is_receiver {
                    *self.arrow_has_receiver.m() = true;
                }
                i += 1;
            }
        }
        let mut child = current.first_child();
        while child.base.has_value_2() {
            self_.call(self_, child.deref_mut());
            child = child.arrow_mut_2().next_sibling();
        }
    }
}

impl DebugScopeInfoTestSyntheticAndReceiverVariablesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DebugScopeInfoTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEBUG_SCOPE_INFO_TEST_SYNTHETIC_AND_RECEIVER_VARIABLES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DebugScopeInfoTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugScopeInfoTestSyntheticAndReceiverVariablesTestVtable {
    pub destroy: unsafe fn(*mut DebugScopeInfoTestSyntheticAndReceiverVariablesTest),
    pub delete: unsafe fn(*mut DebugScopeInfoTestSyntheticAndReceiverVariablesTest),
    pub set_up: unsafe fn(*mut DebugScopeInfoTestSyntheticAndReceiverVariablesTest),
    pub tear_down: unsafe fn(*mut DebugScopeInfoTestSyntheticAndReceiverVariablesTest),
    pub test_body: unsafe fn(*mut DebugScopeInfoTestSyntheticAndReceiverVariablesTest),
    pub setup:
        unsafe fn(*mut DebugScopeInfoTestSyntheticAndReceiverVariablesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEBUG_SCOPE_INFO_TEST_SYNTHETIC_AND_RECEIVER_VARIABLES_TEST_VTABLE: rt::Const<(
    rt::VTable<DebugScopeInfoTestSyntheticAndReceiverVariablesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DebugScopeInfoTestSyntheticAndReceiverVariablesTestVtable {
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

/// Builds a source string by repeating `pattern` `count` times, substituting the
/// current index for each "%d".
pub unsafe fn repeat(ret: Ptr<string>, pattern: Ptr<i8>, count: i32) {
    *ret.m() = string::new();
    let _result = rt::guard(ret);
    for i in 0..count {
        let mut p = pattern;
        while *p != 0 {
            if *p.add(0) as u8 == b'%' && *p.add(1) as u8 == b'd' {
                {
                    rt::temp!(t, string);
                    ret.add_assign({
                        to_string(t.p().raw(), i);
                        t.live()
                    });
                }
                p = p.add(1);
            } else {
                ret.add_assign_i8(*p);
            }
            p = p.add(1);
        }
    }
    core::mem::forget(_result);
}

/// How many declarations each test generates. Chosen to be large enough that
/// the resulting indices and counts need the full 32-bit fields.
pub const MANY_CONTEXT_VARIABLES: i32 = 9000;

pub static MANY_CONTEXT_VARIABLES_STATIC: rt::Const<i32> = rt::Const::new(MANY_CONTEXT_VARIABLES);

pub const MANY_PARAMETERS: i32 = 40000;

pub static MANY_PARAMETERS_STATIC: rt::Const<i32> = rt::Const::new(MANY_PARAMETERS);

pub const MANY_LOCALS: i32 = 70000;

pub static MANY_LOCALS_STATIC: rt::Const<i32> = rt::Const::new(MANY_LOCALS);

/// A sloppy direct eval forces context allocation of every variable, and
/// DeclarationScope::allocate_locals() allocates the function variable last, so
/// it ends up with the highest context slot index in the scope.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugScopeInfoTestFunctionVariableWithLargeContextIndexTest {
    pub base: DebugScopeInfoTest,
}

rt::derives!(DebugScopeInfoTestFunctionVariableWithLargeContextIndexTest, base: DebugScopeInfoTest);

impl DebugScopeInfoTestFunctionVariableWithLargeContextIndexTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        rt::scoped!(
            string,
            source = string::with_value(c"var g = (function foo() {\n".p(), rt::zeroed!(allocator<i8>))
        );
        {
            rt::object!(string, t = repeat(c"  var v%d = %d;\n".p(), MANY_CONTEXT_VARIABLES));
            source.add_assign(t);
        }
        source.add_assign_2(c"  eval(\"\");\n  return foo;\n});".p());
        rt::scoped!(ParsedScript, parsed = self.parse_and_serialize(source.c_str()));
        let info = <DirectHandle<DebugScriptScopeInfo>>::from_handle(parsed.scope_info);
        let script = DebugScriptScope::from_index(info, 0);
        let func = script.first_child();
        assert_true!(
            func.base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"func.has_value()",
            917
        );
        assert_true!(
            func.arrow_mut_2().has_function_variable(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"func->has_function_variable()",
            918
        );
        let pair { first: alloc_info, second: index } = func.arrow_mut_2().function_variable_info();
        expect_eq!(
            alloc_info.p(),
            Ptr::to(&mut VariableAllocationInfo::CONTEXT),
            VariableAllocationInfo,
            VariableAllocationInfo,
            c"alloc_info",
            c"VariableAllocationInfo::CONTEXT",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            921
        );
        expect_gt!(
            index.p(),
            MANY_CONTEXT_VARIABLES_STATIC.p(),
            c"index",
            c"kManyContextVariables",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            922
        );
        verify_scope_tree_parity(parsed.script_scope().cast(), script);
    }
}

pub static DEBUG_SCOPE_INFO_TEST_FUNCTION_VARIABLE_WITH_LARGE_CONTEXT_INDEX_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_debug_scope_info_test_function_variable_with_large_context_index_test_test_info() {
    *DEBUG_SCOPE_INFO_TEST_FUNCTION_VARIABLE_WITH_LARGE_CONTEXT_INDEX_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DebugScopeInfoTest".p(), rt::zeroed!(allocator<i8>))).0), c"FunctionVariableWithLargeContextIndex".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 907)).0), get_type_id_debug_scope_info_test(), SuiteApiResolver::<DebugScopeInfoTest>::get_set_up_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 907), SuiteApiResolver::<DebugScopeInfoTest>::get_tear_down_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 907), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDebugScopeInfoTestFunctionVariableWithLargeContextIndexTest>(TestFactoryImpl::<DebugScopeInfoTestFunctionVariableWithLargeContextIndexTest>::new_debug_scope_info_test_function_variable_with_large_context_index_test())).0).release().cast())
    };
}

impl DebugScopeInfoTestFunctionVariableWithLargeContextIndexTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DebugScopeInfoTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEBUG_SCOPE_INFO_TEST_FUNCTION_VARIABLE_WITH_LARGE_CONTEXT_INDEX_TEST_VTABLE));
        // A sloppy direct eval forces context allocation of every variable, and
        // DeclarationScope::allocate_locals() allocates the function variable last, so
        // it ends up with the highest context slot index in the scope.
    }

    #[inline]
    pub unsafe fn destroy(&self) { DebugScopeInfoTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugScopeInfoTestFunctionVariableWithLargeContextIndexTestVtable {
    pub destroy: unsafe fn(*mut DebugScopeInfoTestFunctionVariableWithLargeContextIndexTest),
    pub delete: unsafe fn(*mut DebugScopeInfoTestFunctionVariableWithLargeContextIndexTest),
    pub set_up: unsafe fn(*mut DebugScopeInfoTestFunctionVariableWithLargeContextIndexTest),
    pub tear_down: unsafe fn(*mut DebugScopeInfoTestFunctionVariableWithLargeContextIndexTest),
    pub test_body: unsafe fn(*mut DebugScopeInfoTestFunctionVariableWithLargeContextIndexTest),
    pub setup: unsafe fn(
        *mut DebugScopeInfoTestFunctionVariableWithLargeContextIndexTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEBUG_SCOPE_INFO_TEST_FUNCTION_VARIABLE_WITH_LARGE_CONTEXT_INDEX_TEST_VTABLE: rt::Const<(
    rt::VTable<DebugScopeInfoTestFunctionVariableWithLargeContextIndexTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DebugScopeInfoTestFunctionVariableWithLargeContextIndexTestVtable {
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

/// Same, for the 'arguments' variable, which is allocated after all parameters.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugScopeInfoTestArgumentsWithLargeContextIndexTest {
    pub base: DebugScopeInfoTest,
}

rt::derives!(DebugScopeInfoTestArgumentsWithLargeContextIndexTest, base: DebugScopeInfoTest);

impl DebugScopeInfoTestArgumentsWithLargeContextIndexTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        rt::scoped!(string, source = string::with_value(c"function g(".p(), rt::zeroed!(allocator<i8>)));
        {
            rt::object!(string, t = repeat(c"q%d,".p(), MANY_CONTEXT_VARIABLES));
            source.add_assign(t);
        }
        source.add_assign_2(c"qLast) { eval(\"\"); return arguments; }".p());
        rt::scoped!(ParsedScript, parsed = self.parse_and_serialize(source.c_str()));
        let info = <DirectHandle<DebugScriptScopeInfo>>::from_handle(parsed.scope_info);
        let script = DebugScriptScope::from_index(info, 0);
        let func = script.first_child();
        assert_true!(
            func.base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"func.has_value()",
            938
        );
        assert_true!(
            func.arrow_mut_2().has_arguments(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"func->has_arguments()",
            939
        );
        let pair { first: alloc_info, second: index } = func.arrow_mut_2().arguments_info();
        expect_eq!(
            alloc_info.p(),
            Ptr::to(&mut VariableAllocationInfo::CONTEXT),
            VariableAllocationInfo,
            VariableAllocationInfo,
            c"alloc_info",
            c"VariableAllocationInfo::CONTEXT",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            942
        );
        expect_gt!(
            index.p(),
            MANY_CONTEXT_VARIABLES_STATIC.p(),
            c"index",
            c"kManyContextVariables",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            943
        );
        verify_scope_tree_parity(parsed.script_scope().cast(), script);
    }
}

pub static DEBUG_SCOPE_INFO_TEST_ARGUMENTS_WITH_LARGE_CONTEXT_INDEX_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_debug_scope_info_test_arguments_with_large_context_index_test_test_info() {
    *DEBUG_SCOPE_INFO_TEST_ARGUMENTS_WITH_LARGE_CONTEXT_INDEX_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DebugScopeInfoTest".p(), rt::zeroed!(allocator<i8>))).0), c"ArgumentsWithLargeContextIndex".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 928)).0), get_type_id_debug_scope_info_test(), SuiteApiResolver::<DebugScopeInfoTest>::get_set_up_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 928), SuiteApiResolver::<DebugScopeInfoTest>::get_tear_down_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 928), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDebugScopeInfoTestArgumentsWithLargeContextIndexTest>(TestFactoryImpl::<DebugScopeInfoTestArgumentsWithLargeContextIndexTest>::new_debug_scope_info_test_arguments_with_large_context_index_test())).0).release().cast())
    };
}

impl DebugScopeInfoTestArgumentsWithLargeContextIndexTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DebugScopeInfoTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEBUG_SCOPE_INFO_TEST_ARGUMENTS_WITH_LARGE_CONTEXT_INDEX_TEST_VTABLE));
        // Same, for the 'arguments' variable, which is allocated after all parameters.
    }

    #[inline]
    pub unsafe fn destroy(&self) { DebugScopeInfoTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugScopeInfoTestArgumentsWithLargeContextIndexTestVtable {
    pub destroy: unsafe fn(*mut DebugScopeInfoTestArgumentsWithLargeContextIndexTest),
    pub delete: unsafe fn(*mut DebugScopeInfoTestArgumentsWithLargeContextIndexTest),
    pub set_up: unsafe fn(*mut DebugScopeInfoTestArgumentsWithLargeContextIndexTest),
    pub tear_down: unsafe fn(*mut DebugScopeInfoTestArgumentsWithLargeContextIndexTest),
    pub test_body: unsafe fn(*mut DebugScopeInfoTestArgumentsWithLargeContextIndexTest),
    pub setup:
        unsafe fn(*mut DebugScopeInfoTestArgumentsWithLargeContextIndexTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEBUG_SCOPE_INFO_TEST_ARGUMENTS_WITH_LARGE_CONTEXT_INDEX_TEST_VTABLE: rt::Const<(
    rt::VTable<DebugScopeInfoTestArgumentsWithLargeContextIndexTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DebugScopeInfoTestArgumentsWithLargeContextIndexTestVtable {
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

/// Parameters are part of Scope::locals() and their index goes up to
/// Code::MAX_ARGUMENTS - 1.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugScopeInfoTestVariableWithLargeParameterSlotIndexTest {
    pub base: DebugScopeInfoTest,
}

rt::derives!(DebugScopeInfoTestVariableWithLargeParameterSlotIndexTest, base: DebugScopeInfoTest);

impl DebugScopeInfoTestVariableWithLargeParameterSlotIndexTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        rt::scoped!(string, source = string::with_value(c"function f(".p(), rt::zeroed!(allocator<i8>)));
        {
            rt::object!(string, t = repeat(c"p%d,".p(), MANY_PARAMETERS));
            source.add_assign(t);
        }
        source.add_assign_2(c"pLast) { return p0; }".p());
        rt::scoped!(ParsedScript, parsed = self.parse_and_serialize(source.c_str()));
        let info = <DirectHandle<DebugScriptScopeInfo>>::from_handle(parsed.scope_info);
        let script = DebugScriptScope::from_index(info, 0);
        let func = script.first_child();
        assert_true!(
            func.base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"func.has_value()",
            960
        );
        let mut max_index: i32 = -1;
        let mut i: i32 = 0;
        while i < func.arrow_mut_2().variable_count() {
            let var = func.arrow_mut_2().variable(i);
            if matches!(var.location, VariableLocation::PARAMETER) {
                if var.index > max_index {
                    max_index = var.index;
                }
            }
            i += 1;
        }
        expect_ge_2!(
            max_index.p(),
            MANY_PARAMETERS_STATIC.p(),
            c"max_index",
            c"kManyParameters",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            969
        );
        verify_scope_tree_parity(parsed.script_scope().cast(), script);
    }
}

pub static DEBUG_SCOPE_INFO_TEST_VARIABLE_WITH_LARGE_PARAMETER_SLOT_INDEX_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_debug_scope_info_test_variable_with_large_parameter_slot_index_test_test_info() {
    *DEBUG_SCOPE_INFO_TEST_VARIABLE_WITH_LARGE_PARAMETER_SLOT_INDEX_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DebugScopeInfoTest".p(), rt::zeroed!(allocator<i8>))).0), c"VariableWithLargeParameterSlotIndex".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 950)).0), get_type_id_debug_scope_info_test(), SuiteApiResolver::<DebugScopeInfoTest>::get_set_up_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 950), SuiteApiResolver::<DebugScopeInfoTest>::get_tear_down_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 950), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDebugScopeInfoTestVariableWithLargeParameterSlotIndexTest>(TestFactoryImpl::<DebugScopeInfoTestVariableWithLargeParameterSlotIndexTest>::new_debug_scope_info_test_variable_with_large_parameter_slot_index_test())).0).release().cast())
    };
}

impl DebugScopeInfoTestVariableWithLargeParameterSlotIndexTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DebugScopeInfoTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEBUG_SCOPE_INFO_TEST_VARIABLE_WITH_LARGE_PARAMETER_SLOT_INDEX_TEST_VTABLE));
        // Parameters are part of Scope::locals() and their index goes up to
        // Code::MAX_ARGUMENTS - 1.
    }

    #[inline]
    pub unsafe fn destroy(&self) { DebugScopeInfoTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugScopeInfoTestVariableWithLargeParameterSlotIndexTestVtable {
    pub destroy: unsafe fn(*mut DebugScopeInfoTestVariableWithLargeParameterSlotIndexTest),
    pub delete: unsafe fn(*mut DebugScopeInfoTestVariableWithLargeParameterSlotIndexTest),
    pub set_up: unsafe fn(*mut DebugScopeInfoTestVariableWithLargeParameterSlotIndexTest),
    pub tear_down: unsafe fn(*mut DebugScopeInfoTestVariableWithLargeParameterSlotIndexTest),
    pub test_body: unsafe fn(*mut DebugScopeInfoTestVariableWithLargeParameterSlotIndexTest),
    pub setup:
        unsafe fn(*mut DebugScopeInfoTestVariableWithLargeParameterSlotIndexTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEBUG_SCOPE_INFO_TEST_VARIABLE_WITH_LARGE_PARAMETER_SLOT_INDEX_TEST_VTABLE: rt::Const<(
    rt::VTable<DebugScopeInfoTestVariableWithLargeParameterSlotIndexTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DebugScopeInfoTestVariableWithLargeParameterSlotIndexTestVtable {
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

/// A single scope can declare a very large number of locals.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugScopeInfoTestScopeWithVeryManyVariablesTest {
    pub base: DebugScopeInfoTest,
}

rt::derives!(DebugScopeInfoTestScopeWithVeryManyVariablesTest, base: DebugScopeInfoTest);

impl DebugScopeInfoTestScopeWithVeryManyVariablesTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        rt::scoped!(string, source = string::with_value(c"function h() {\n".p(), rt::zeroed!(allocator<i8>)));
        {
            rt::object!(string, t = repeat(c"var w%d;\n".p(), MANY_LOCALS));
            source.add_assign(t);
        }
        source.add_assign_2(c"return w0;\n}".p());
        rt::scoped!(ParsedScript, parsed = self.parse_and_serialize(source.c_str()));
        let info = <DirectHandle<DebugScriptScopeInfo>>::from_handle(parsed.scope_info);
        let script = DebugScriptScope::from_index(info, 0);
        let func = script.first_child();
        assert_true!(
            func.base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"func.has_value()",
            985
        );
        expect_ge_2!(
            Ptr::to(&mut func.arrow_mut_2().variable_count()),
            MANY_LOCALS_STATIC.p(),
            c"func->variable_count()",
            c"kManyLocals",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            986
        );
        verify_scope_tree_parity(parsed.script_scope().cast(), script);
    }
}

pub static DEBUG_SCOPE_INFO_TEST_SCOPE_WITH_VERY_MANY_VARIABLES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_debug_scope_info_test_scope_with_very_many_variables_test_test_info() {
    *DEBUG_SCOPE_INFO_TEST_SCOPE_WITH_VERY_MANY_VARIABLES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DebugScopeInfoTest".p(), rt::zeroed!(allocator<i8>))).0), c"ScopeWithVeryManyVariables".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 975)).0), get_type_id_debug_scope_info_test(), SuiteApiResolver::<DebugScopeInfoTest>::get_set_up_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 975), SuiteApiResolver::<DebugScopeInfoTest>::get_tear_down_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 975), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDebugScopeInfoTestScopeWithVeryManyVariablesTest>(TestFactoryImpl::<DebugScopeInfoTestScopeWithVeryManyVariablesTest>::new_debug_scope_info_test_scope_with_very_many_variables_test())).0).release().cast())
    };
}

impl DebugScopeInfoTestScopeWithVeryManyVariablesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DebugScopeInfoTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEBUG_SCOPE_INFO_TEST_SCOPE_WITH_VERY_MANY_VARIABLES_TEST_VTABLE));
        // A single scope can declare a very large number of locals.
    }

    #[inline]
    pub unsafe fn destroy(&self) { DebugScopeInfoTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugScopeInfoTestScopeWithVeryManyVariablesTestVtable {
    pub destroy: unsafe fn(*mut DebugScopeInfoTestScopeWithVeryManyVariablesTest),
    pub delete: unsafe fn(*mut DebugScopeInfoTestScopeWithVeryManyVariablesTest),
    pub set_up: unsafe fn(*mut DebugScopeInfoTestScopeWithVeryManyVariablesTest),
    pub tear_down: unsafe fn(*mut DebugScopeInfoTestScopeWithVeryManyVariablesTest),
    pub test_body: unsafe fn(*mut DebugScopeInfoTestScopeWithVeryManyVariablesTest),
    pub setup: unsafe fn(*mut DebugScopeInfoTestScopeWithVeryManyVariablesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEBUG_SCOPE_INFO_TEST_SCOPE_WITH_VERY_MANY_VARIABLES_TEST_VTABLE: rt::Const<(
    rt::VTable<DebugScopeInfoTestScopeWithVeryManyVariablesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DebugScopeInfoTestScopeWithVeryManyVariablesTestVtable {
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

/// Same declarations, but a sloppy direct eval forces all of them into the
/// context. The highest context slot index then lands beyond 2^16, which is
/// what requires slot_index to be wider than 16 bits. (In the test above the
/// locals are unused and stay unallocated at index -1.)
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugScopeInfoTestContextSlotIndexAboveUint16MaxTest {
    pub base: DebugScopeInfoTest,
}

rt::derives!(DebugScopeInfoTestContextSlotIndexAboveUint16MaxTest, base: DebugScopeInfoTest);

impl DebugScopeInfoTestContextSlotIndexAboveUint16MaxTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        rt::scoped!(string, source = string::with_value(c"function h() {\n".p(), rt::zeroed!(allocator<i8>)));
        {
            rt::object!(string, t = repeat(c"var w%d;\n".p(), MANY_LOCALS));
            source.add_assign(t);
        }
        source.add_assign_2(c"eval(\"\");\nreturn w0;\n}".p());
        rt::scoped!(ParsedScript, parsed = self.parse_and_serialize(source.c_str()));
        let info = <DirectHandle<DebugScriptScopeInfo>>::from_handle(parsed.scope_info);
        let script = DebugScriptScope::from_index(info, 0);
        let func = script.first_child();
        assert_true!(
            func.base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"func.has_value()",
            1005
        );
        let mut max_index: i32 = -1;
        let mut i: i32 = 0;
        while i < func.arrow_mut_2().variable_count() {
            let var = func.arrow_mut_2().variable(i);
            if matches!(var.location, VariableLocation::CONTEXT) {
                if var.index > max_index {
                    max_index = var.index;
                }
            }
            i += 1;
        }
        expect_gt!(
            max_index.p(),
            Ptr::to(&mut 0xFFFF),
            c"max_index",
            c"0xFFFF",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            1014
        );
        verify_scope_tree_parity(parsed.script_scope().cast(), script);
    }
}

pub static DEBUG_SCOPE_INFO_TEST_CONTEXT_SLOT_INDEX_ABOVE_UINT16_MAX_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_debug_scope_info_test_context_slot_index_above_uint16_max_test_test_info() {
    *DEBUG_SCOPE_INFO_TEST_CONTEXT_SLOT_INDEX_ABOVE_UINT16_MAX_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DebugScopeInfoTest".p(), rt::zeroed!(allocator<i8>))).0), c"ContextSlotIndexAboveUint16Max".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 995)).0), get_type_id_debug_scope_info_test(), SuiteApiResolver::<DebugScopeInfoTest>::get_set_up_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 995), SuiteApiResolver::<DebugScopeInfoTest>::get_tear_down_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 995), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDebugScopeInfoTestContextSlotIndexAboveUint16MaxTest>(TestFactoryImpl::<DebugScopeInfoTestContextSlotIndexAboveUint16MaxTest>::new_debug_scope_info_test_context_slot_index_above_uint16_max_test())).0).release().cast())
    };
}

impl DebugScopeInfoTestContextSlotIndexAboveUint16MaxTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DebugScopeInfoTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEBUG_SCOPE_INFO_TEST_CONTEXT_SLOT_INDEX_ABOVE_UINT16_MAX_TEST_VTABLE));
        // Same declarations, but a sloppy direct eval forces all of them into the
        // context. The highest context slot index then lands beyond 2^16, which is
        // what requires slot_index to be wider than 16 bits. (In the test above the
        // locals are unused and stay unallocated at index -1.)
    }

    #[inline]
    pub unsafe fn destroy(&self) { DebugScopeInfoTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugScopeInfoTestContextSlotIndexAboveUint16MaxTestVtable {
    pub destroy: unsafe fn(*mut DebugScopeInfoTestContextSlotIndexAboveUint16MaxTest),
    pub delete: unsafe fn(*mut DebugScopeInfoTestContextSlotIndexAboveUint16MaxTest),
    pub set_up: unsafe fn(*mut DebugScopeInfoTestContextSlotIndexAboveUint16MaxTest),
    pub tear_down: unsafe fn(*mut DebugScopeInfoTestContextSlotIndexAboveUint16MaxTest),
    pub test_body: unsafe fn(*mut DebugScopeInfoTestContextSlotIndexAboveUint16MaxTest),
    pub setup:
        unsafe fn(*mut DebugScopeInfoTestContextSlotIndexAboveUint16MaxTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEBUG_SCOPE_INFO_TEST_CONTEXT_SLOT_INDEX_ABOVE_UINT16_MAX_TEST_VTABLE: rt::Const<(
    rt::VTable<DebugScopeInfoTestContextSlotIndexAboveUint16MaxTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DebugScopeInfoTestContextSlotIndexAboveUint16MaxTestVtable {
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
pub struct DebugScopeInfoTestDebugScriptScopeInfoSideTableTest {
    pub base: DebugScopeInfoTest,
}

rt::derives!(DebugScopeInfoTestDebugScriptScopeInfoSideTableTest, base: DebugScopeInfoTest);

impl DebugScopeInfoTestDebugScriptScopeInfoSideTableTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        rt::scoped!(ParsedScript, parsed1 = self.parse_and_serialize(c"let a = 1;".p()));
        rt::scoped!(ParsedScript, parsed2 = self.parse_and_serialize(c"let b = 2;".p()));
        let src1 = self.isolate().factory().new_string_from_ascii_checked(c"let a = 1;".p(), AllocationType::Young);
        let script1 =
            self.isolate().factory().new_script(DirectHandleString::from_handle_string(src1), ScriptEventType::Create);
        let src2 = self.isolate().factory().new_string_from_ascii_checked(c"let b = 2;".p(), AllocationType::Young);
        let script2 =
            self.isolate().factory().new_script(DirectHandleString::from_handle_string(src2), ScriptEventType::Create);
        let debug = self.isolate().debug();
        // Initially, no scope info in the debug side table.
        expect_true!(
            debug.get_script_scope_info(DirectHandle::from_handle(script1)).is_null(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"debug->GetScriptScopeInfo(script1).is_null()",
            1035
        );
        expect_true!(
            debug.get_script_scope_info(DirectHandle::from_handle(script2)).is_null(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"debug->GetScriptScopeInfo(script2).is_null()",
            1036
        );
        // Set scope infos.
        debug.set_script_scope_info(DirectHandle::from_handle(script1), DirectHandle::from_handle(parsed1.scope_info));
        debug.set_script_scope_info(DirectHandle::from_handle(script2), DirectHandle::from_handle(parsed2.scope_info));
        // Retrieve and verify cached scope infos.
        let cached1 = debug.get_script_scope_info(DirectHandle::from_handle(script1));
        assert_false!(
            cached1.is_null(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"cached1.is_null()",
            1044
        );
        expect_eq!(
            Ptr::to(&mut cached1.deref()),
            Ptr::to(&mut parsed1.scope_info.deref()),
            Tagged<DebugScriptScopeInfo>,
            Tagged<DebugScriptScopeInfo>,
            c"*cached1",
            c"*parsed1.scope_info",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            1045
        );
        let cached2 = debug.get_script_scope_info(DirectHandle::from_handle(script2));
        assert_false!(
            cached2.is_null(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"cached2.is_null()",
            1048
        );
        expect_eq!(
            Ptr::to(&mut cached2.deref()),
            Ptr::to(&mut parsed2.scope_info.deref()),
            Tagged<DebugScriptScopeInfo>,
            Tagged<DebugScriptScopeInfo>,
            c"*cached2",
            c"*parsed2.scope_info",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            1049
        );
        // Update existing entry.
        debug.set_script_scope_info(DirectHandle::from_handle(script1), DirectHandle::from_handle(parsed2.scope_info));
        let updated1 = debug.get_script_scope_info(DirectHandle::from_handle(script1));
        assert_false!(
            updated1.is_null(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"updated1.is_null()",
            1054
        );
        expect_eq!(
            Ptr::to(&mut updated1.deref()),
            Ptr::to(&mut parsed2.scope_info.deref()),
            Tagged<DebugScriptScopeInfo>,
            Tagged<DebugScriptScopeInfo>,
            c"*updated1",
            c"*parsed2.scope_info",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            1055
        );
        // clear_script_scope_infos clears all entries.
        debug.clear_script_scope_infos();
        expect_true!(
            debug.get_script_scope_info(DirectHandle::from_handle(script1)).is_null(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"debug->GetScriptScopeInfo(script1).is_null()",
            1059
        );
        expect_true_2!(
            debug.get_script_scope_info(DirectHandle::from_handle(script2)).is_null(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"debug->GetScriptScopeInfo(script2).is_null()",
            1060
        );
    }
}

pub static DEBUG_SCOPE_INFO_TEST_DEBUG_SCRIPT_SCOPE_INFO_SIDE_TABLE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_debug_scope_info_test_debug_script_scope_info_side_table_test_test_info() {
    *DEBUG_SCOPE_INFO_TEST_DEBUG_SCRIPT_SCOPE_INFO_SIDE_TABLE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DebugScopeInfoTest".p(), rt::zeroed!(allocator<i8>))).0), c"DebugScriptScopeInfoSideTable".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1019)).0), get_type_id_debug_scope_info_test(), SuiteApiResolver::<DebugScopeInfoTest>::get_set_up_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 1019), SuiteApiResolver::<DebugScopeInfoTest>::get_tear_down_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 1019), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDebugScopeInfoTestDebugScriptScopeInfoSideTableTest>(TestFactoryImpl::<DebugScopeInfoTestDebugScriptScopeInfoSideTableTest>::new_debug_scope_info_test_debug_script_scope_info_side_table_test())).0).release().cast())
    };
}

impl DebugScopeInfoTestDebugScriptScopeInfoSideTableTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DebugScopeInfoTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEBUG_SCOPE_INFO_TEST_DEBUG_SCRIPT_SCOPE_INFO_SIDE_TABLE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DebugScopeInfoTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugScopeInfoTestDebugScriptScopeInfoSideTableTestVtable {
    pub destroy: unsafe fn(*mut DebugScopeInfoTestDebugScriptScopeInfoSideTableTest),
    pub delete: unsafe fn(*mut DebugScopeInfoTestDebugScriptScopeInfoSideTableTest),
    pub set_up: unsafe fn(*mut DebugScopeInfoTestDebugScriptScopeInfoSideTableTest),
    pub tear_down: unsafe fn(*mut DebugScopeInfoTestDebugScriptScopeInfoSideTableTest),
    pub test_body: unsafe fn(*mut DebugScopeInfoTestDebugScriptScopeInfoSideTableTest),
    pub setup:
        unsafe fn(*mut DebugScopeInfoTestDebugScriptScopeInfoSideTableTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEBUG_SCOPE_INFO_TEST_DEBUG_SCRIPT_SCOPE_INFO_SIDE_TABLE_TEST_VTABLE: rt::Const<(
    rt::VTable<DebugScopeInfoTestDebugScriptScopeInfoSideTableTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DebugScopeInfoTestDebugScriptScopeInfoSideTableTestVtable {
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
pub struct DebugScopeInfoTestSideTableClearedOnUnloadTest {
    pub base: DebugScopeInfoTest,
}

rt::derives!(DebugScopeInfoTestSideTableClearedOnUnloadTest, base: DebugScopeInfoTest);

impl DebugScopeInfoTestSideTableClearedOnUnloadTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        rt::scoped!(ParsedScript, parsed = self.parse_and_serialize(c"let x = 42;".p()));
        let src = self.isolate().factory().new_string_from_ascii_checked(c"let x = 42;".p(), AllocationType::Young);
        let script =
            self.isolate().factory().new_script(DirectHandleString::from_handle_string(src), ScriptEventType::Create);
        let debug = self.isolate().debug();
        debug.set_script_scope_info(DirectHandle::from_handle(script), DirectHandle::from_handle(parsed.scope_info));
        expect_false!(
            debug.get_script_scope_info(DirectHandle::from_handle(script)).is_null(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"debug->GetScriptScopeInfo(script).is_null()",
            1072
        );
        let mut delegate = EmptyDelegate::new();
        set_debug_delegate(
            WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            delegate.p().cast(),
        );
        set_debug_delegate(
            WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            Ptr::null(),
        );
        expect_true_2!(
            debug.get_script_scope_info(DirectHandle::from_handle(script)).is_null(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"debug->GetScriptScopeInfo(script).is_null()",
            1079
        );
    }
}

pub static DEBUG_SCOPE_INFO_TEST_SIDE_TABLE_CLEARED_ON_UNLOAD_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_debug_scope_info_test_side_table_cleared_on_unload_test_test_info() {
    *DEBUG_SCOPE_INFO_TEST_SIDE_TABLE_CLEARED_ON_UNLOAD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DebugScopeInfoTest".p(), rt::zeroed!(allocator<i8>))).0), c"SideTableClearedOnUnload".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1063)).0), get_type_id_debug_scope_info_test(), SuiteApiResolver::<DebugScopeInfoTest>::get_set_up_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 1063), SuiteApiResolver::<DebugScopeInfoTest>::get_tear_down_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 1063), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDebugScopeInfoTestSideTableClearedOnUnloadTest>(TestFactoryImpl::<DebugScopeInfoTestSideTableClearedOnUnloadTest>::new_debug_scope_info_test_side_table_cleared_on_unload_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmptyDelegate {
    pub base: DebugDelegate,
}

rt::derives!(EmptyDelegate, base: DebugDelegate);

impl EmptyDelegate {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: DebugDelegate::new() };
        this.vptr = Ptr::new(rt::table!(EMPTY_DELEGATE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { DebugDelegate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmptyDelegateVtable {
    pub destroy: unsafe fn(*mut EmptyDelegate),
    pub delete: unsafe fn(*mut EmptyDelegate),
    pub script_compiled: unsafe fn(*mut EmptyDelegate, usize, bool),
    pub break_program_requested: unsafe fn(*mut EmptyDelegate, usize, *const vector<i32, allocator<i32>>, u32),
    pub break_on_instrumentation: unsafe fn(*mut EmptyDelegate, usize, i32) -> i32,
    pub exception_thrown: unsafe fn(*mut EmptyDelegate, usize, usize, usize, bool, u32),
    pub is_function_blackboxed: unsafe fn(*mut EmptyDelegate, usize, *const Location, *const Location) -> bool,
    pub should_be_skipped: unsafe fn(*mut EmptyDelegate, usize, i32, i32) -> bool,
    pub should_enter_function: unsafe fn(*mut EmptyDelegate, usize, *const Location, *const Location) -> bool,
    pub breakpoint_condition_evaluated: unsafe fn(*mut EmptyDelegate, usize, i32, bool, usize),
}

pub static EMPTY_DELEGATE_VTABLE: rt::Const<(rt::VTable<EmptyDelegateVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: EmptyDelegateVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        script_compiled: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut DebugDelegate).script_compiled(rt::same_bytes(p1), p2)
        },
        break_program_requested: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut DebugDelegate).break_program_requested(
                rt::same_bytes(p1),
                Ptr::new(p2),
                rt::same_bytes(p3),
            )
        },
        break_on_instrumentation: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut DebugDelegate).break_on_instrumentation(rt::same_bytes(p1), p2) as i32
        },
        exception_thrown: |p0, p1, p2, p3, p4, p5| unsafe {
            Ptr::new(p0 as *mut DebugDelegate).exception_thrown(
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
                p4,
                ExceptionType::from_raw(p5),
            )
        },
        is_function_blackboxed: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut DebugDelegate).is_function_blackboxed(rt::same_bytes(p1), Ptr::new(p2), Ptr::new(p3))
        },
        should_be_skipped: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut DebugDelegate).should_be_skipped(rt::same_bytes(p1), p2, p3)
        },
        should_enter_function: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut DebugDelegate).should_enter_function(rt::same_bytes(p1), Ptr::new(p2), Ptr::new(p3))
        },
        breakpoint_condition_evaluated: |p0, p1, p2, p3, p4| unsafe {
            Ptr::new(p0 as *mut DebugDelegate).breakpoint_condition_evaluated(
                rt::same_bytes(p1),
                p2,
                p3,
                rt::same_bytes(p4),
            )
        },
    },
},));

impl DebugScopeInfoTestSideTableClearedOnUnloadTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DebugScopeInfoTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEBUG_SCOPE_INFO_TEST_SIDE_TABLE_CLEARED_ON_UNLOAD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DebugScopeInfoTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugScopeInfoTestSideTableClearedOnUnloadTestVtable {
    pub destroy: unsafe fn(*mut DebugScopeInfoTestSideTableClearedOnUnloadTest),
    pub delete: unsafe fn(*mut DebugScopeInfoTestSideTableClearedOnUnloadTest),
    pub set_up: unsafe fn(*mut DebugScopeInfoTestSideTableClearedOnUnloadTest),
    pub tear_down: unsafe fn(*mut DebugScopeInfoTestSideTableClearedOnUnloadTest),
    pub test_body: unsafe fn(*mut DebugScopeInfoTestSideTableClearedOnUnloadTest),
    pub setup: unsafe fn(*mut DebugScopeInfoTestSideTableClearedOnUnloadTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEBUG_SCOPE_INFO_TEST_SIDE_TABLE_CLEARED_ON_UNLOAD_TEST_VTABLE: rt::Const<(
    rt::VTable<DebugScopeInfoTestSideTableClearedOnUnloadTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DebugScopeInfoTestSideTableClearedOnUnloadTestVtable {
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
pub struct DebugScopeInfoTestEnsureDebugScriptScopeInfoTest {
    pub base: DebugScopeInfoTest,
}

rt::derives!(DebugScopeInfoTestEnsureDebugScriptScopeInfoTest, base: DebugScopeInfoTest);

impl DebugScopeInfoTestEnsureDebugScriptScopeInfoTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        let foo =
            self.run_js_js_function(c"function foo() { let a = 1; function bar() { return a; } return bar; } foo;".p());
        let script = <DirectHandle<Script>>::with_object(
            cast::<Script, HeapObject, _, Tagged<Script>>(foo.shared().script()),
            self.isolate(),
        );
        expect_true!(
            self.isolate().debug().get_script_scope_info(script).is_null(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"isolate()->debug()->GetScriptScopeInfo(script).is_null()",
            1089
        );
        let info = ensure_debug_script_scope_info(self.isolate(), script);
        assert_false!(
            info.base.is_null(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"info.is_null()",
            1092
        );
        let cached_info = self.isolate().debug().get_script_scope_info(script);
        assert_false!(
            cached_info.is_null(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"cached_info.is_null()",
            1095
        );
        expect_eq!(
            Ptr::to(&mut info.deref()),
            Ptr::to(&mut cached_info.deref()),
            Tagged<DebugScriptScopeInfo>,
            Tagged<DebugScriptScopeInfo>,
            c"*info",
            c"*cached_info",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            1096
        );
        expect_eq!(
            Ptr::to(&mut info.deref()),
            Ptr::to(&mut ensure_debug_script_scope_info(self.isolate(), script).deref()),
            Tagged<DebugScriptScopeInfo>,
            Tagged<DebugScriptScopeInfo>,
            c"*info",
            c"*EnsureDebugScriptScopeInfo(isolate(), script)",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            1098
        );
        self.isolate().debug().clear_script_scope_infos();
        expect_true_2!(
            self.isolate().debug().get_script_scope_info(script).is_null(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"isolate()->debug()->GetScriptScopeInfo(script).is_null()",
            1100
        );
    }
}

pub static DEBUG_SCOPE_INFO_TEST_ENSURE_DEBUG_SCRIPT_SCOPE_INFO_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_debug_scope_info_test_ensure_debug_script_scope_info_test_test_info() {
    *DEBUG_SCOPE_INFO_TEST_ENSURE_DEBUG_SCRIPT_SCOPE_INFO_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DebugScopeInfoTest".p(), rt::zeroed!(allocator<i8>))).0), c"EnsureDebugScriptScopeInfo".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1082)).0), get_type_id_debug_scope_info_test(), SuiteApiResolver::<DebugScopeInfoTest>::get_set_up_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 1082), SuiteApiResolver::<DebugScopeInfoTest>::get_tear_down_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 1082), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDebugScopeInfoTestEnsureDebugScriptScopeInfoTest>(TestFactoryImpl::<DebugScopeInfoTestEnsureDebugScriptScopeInfoTest>::new_debug_scope_info_test_ensure_debug_script_scope_info_test())).0).release().cast())
    };
}

impl DebugScopeInfoTestEnsureDebugScriptScopeInfoTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DebugScopeInfoTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEBUG_SCOPE_INFO_TEST_ENSURE_DEBUG_SCRIPT_SCOPE_INFO_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DebugScopeInfoTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugScopeInfoTestEnsureDebugScriptScopeInfoTestVtable {
    pub destroy: unsafe fn(*mut DebugScopeInfoTestEnsureDebugScriptScopeInfoTest),
    pub delete: unsafe fn(*mut DebugScopeInfoTestEnsureDebugScriptScopeInfoTest),
    pub set_up: unsafe fn(*mut DebugScopeInfoTestEnsureDebugScriptScopeInfoTest),
    pub tear_down: unsafe fn(*mut DebugScopeInfoTestEnsureDebugScriptScopeInfoTest),
    pub test_body: unsafe fn(*mut DebugScopeInfoTestEnsureDebugScriptScopeInfoTest),
    pub setup: unsafe fn(*mut DebugScopeInfoTestEnsureDebugScriptScopeInfoTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEBUG_SCOPE_INFO_TEST_ENSURE_DEBUG_SCRIPT_SCOPE_INFO_TEST_VTABLE: rt::Const<(
    rt::VTable<DebugScopeInfoTestEnsureDebugScriptScopeInfoTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DebugScopeInfoTestEnsureDebugScriptScopeInfoTestVtable {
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
pub struct DebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalTest {
    pub base: DebugScopeInfoTest,
}

rt::derives!(DebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalTest, base: DebugScopeInfoTest);

impl DebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        let inner = self.run_js_js_function(c"function outer() {\n  'use strict';\n  let outer_lexical = 42;\n  return eval('function inner() { return outer_lexical; } inner;');\n}\nouter();".p());
        let eval_script = <DirectHandle<Script>>::with_object(
            cast::<Script, HeapObject, _, Tagged<Script>>(inner.shared().script()),
            self.isolate(),
        );
        expect_true!(
            eval_script.is_eval(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"eval_script->is_eval()",
            1114
        );
        self.isolate().debug().clear_script_scope_infos();
        expect_true!(
            self.isolate().debug().get_script_scope_info(eval_script).is_null(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"isolate()->debug()->GetScriptScopeInfo(eval_script).is_null()",
            1117
        );
        let info = ensure_debug_script_scope_info(self.isolate(), eval_script);
        assert_false!(
            info.base.is_null(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"info.is_null()",
            1121
        );
        let root_scope = DebugScriptScope::from_index(DirectHandle::from_handle(info), 0);
        expect_true!(
            root_scope.is_eval_scope(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"root_scope.is_eval_scope()",
            1124
        );
        expect_eq!(
            Ptr::to(&mut root_scope.language_mode()),
            Ptr::to(&mut LanguageMode::Strict),
            LanguageMode,
            LanguageMode,
            c"root_scope.language_mode()",
            c"LanguageMode::kStrict",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            1125
        );
        let cached_info = self.isolate().debug().get_script_scope_info(eval_script);
        assert_false!(
            cached_info.is_null(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"cached_info.is_null()",
            1128
        );
        expect_eq_2!(
            Ptr::to(&mut info.deref()),
            Ptr::to(&mut cached_info.deref()),
            Tagged<DebugScriptScopeInfo>,
            Tagged<DebugScriptScopeInfo>,
            c"*info",
            c"*cached_info",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            1129
        );
    }
}

pub static DEBUG_SCOPE_INFO_TEST_ENSURE_DEBUG_SCRIPT_SCOPE_INFO_DIRECT_EVAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_debug_scope_info_test_ensure_debug_script_scope_info_direct_eval_test_test_info() {
    *DEBUG_SCOPE_INFO_TEST_ENSURE_DEBUG_SCRIPT_SCOPE_INFO_DIRECT_EVAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DebugScopeInfoTest".p(), rt::zeroed!(allocator<i8>))).0), c"EnsureDebugScriptScopeInfo_DirectEval".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1103)).0), get_type_id_debug_scope_info_test(), SuiteApiResolver::<DebugScopeInfoTest>::get_set_up_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 1103), SuiteApiResolver::<DebugScopeInfoTest>::get_tear_down_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 1103), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalTest>(TestFactoryImpl::<DebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalTest>::new_debug_scope_info_test_ensure_debug_script_scope_info_direct_eval_test())).0).release().cast())
    };
}

impl DebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DebugScopeInfoTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEBUG_SCOPE_INFO_TEST_ENSURE_DEBUG_SCRIPT_SCOPE_INFO_DIRECT_EVAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DebugScopeInfoTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalTestVtable {
    pub destroy: unsafe fn(*mut DebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalTest),
    pub delete: unsafe fn(*mut DebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalTest),
    pub set_up: unsafe fn(*mut DebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalTest),
    pub tear_down: unsafe fn(*mut DebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalTest),
    pub test_body: unsafe fn(*mut DebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalTest),
    pub setup: unsafe fn(
        *mut DebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEBUG_SCOPE_INFO_TEST_ENSURE_DEBUG_SCRIPT_SCOPE_INFO_DIRECT_EVAL_TEST_VTABLE: rt::Const<(
    rt::VTable<DebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalTestVtable {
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
pub struct DebugScopeInfoTestEnsureDebugScriptScopeInfoIndirectEvalTest {
    pub base: DebugScopeInfoTest,
}

rt::derives!(DebugScopeInfoTestEnsureDebugScriptScopeInfoIndirectEvalTest, base: DebugScopeInfoTest);

impl DebugScopeInfoTestEnsureDebugScriptScopeInfoIndirectEvalTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        let indirect_fn = self.run_js_js_function(c"function outer() {\n  'use strict';\n  return (0, eval)('function indirectInner() { return 1; } indirectInner;');\n}\nouter();".p());
        let eval_script = <DirectHandle<Script>>::with_object(
            cast::<Script, HeapObject, _, Tagged<Script>>(indirect_fn.shared().script()),
            self.isolate(),
        );
        expect_true!(
            eval_script.is_eval(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"eval_script->is_eval()",
            1143
        );
        self.isolate().debug().clear_script_scope_infos();
        expect_true!(
            self.isolate().debug().get_script_scope_info(eval_script).is_null(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"isolate()->debug()->GetScriptScopeInfo(eval_script).is_null()",
            1146
        );
        let info = ensure_debug_script_scope_info(self.isolate(), eval_script);
        assert_false!(
            info.base.is_null(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"info.is_null()",
            1150
        );
        let root_scope = DebugScriptScope::from_index(DirectHandle::from_handle(info), 0);
        expect_true!(
            root_scope.is_eval_scope(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"root_scope.is_eval_scope()",
            1153
        );
        expect_eq!(
            Ptr::to(&mut root_scope.language_mode()),
            Ptr::to(&mut LanguageMode::Sloppy),
            LanguageMode,
            LanguageMode,
            c"root_scope.language_mode()",
            c"LanguageMode::kSloppy",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            1154
        );
        let cached_info = self.isolate().debug().get_script_scope_info(eval_script);
        assert_false!(
            cached_info.is_null(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"cached_info.is_null()",
            1157
        );
        expect_eq_2!(
            Ptr::to(&mut info.deref()),
            Ptr::to(&mut cached_info.deref()),
            Tagged<DebugScriptScopeInfo>,
            Tagged<DebugScriptScopeInfo>,
            c"*info",
            c"*cached_info",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            1158
        );
    }
}

pub static DEBUG_SCOPE_INFO_TEST_ENSURE_DEBUG_SCRIPT_SCOPE_INFO_INDIRECT_EVAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_debug_scope_info_test_ensure_debug_script_scope_info_indirect_eval_test_test_info() {
    *DEBUG_SCOPE_INFO_TEST_ENSURE_DEBUG_SCRIPT_SCOPE_INFO_INDIRECT_EVAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DebugScopeInfoTest".p(), rt::zeroed!(allocator<i8>))).0), c"EnsureDebugScriptScopeInfo_IndirectEval".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1132)).0), get_type_id_debug_scope_info_test(), SuiteApiResolver::<DebugScopeInfoTest>::get_set_up_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 1132), SuiteApiResolver::<DebugScopeInfoTest>::get_tear_down_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 1132), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDebugScopeInfoTestEnsureDebugScriptScopeInfoIndirectEvalTest>(TestFactoryImpl::<DebugScopeInfoTestEnsureDebugScriptScopeInfoIndirectEvalTest>::new_debug_scope_info_test_ensure_debug_script_scope_info_indirect_eval_test())).0).release().cast())
    };
}

impl DebugScopeInfoTestEnsureDebugScriptScopeInfoIndirectEvalTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DebugScopeInfoTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEBUG_SCOPE_INFO_TEST_ENSURE_DEBUG_SCRIPT_SCOPE_INFO_INDIRECT_EVAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DebugScopeInfoTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugScopeInfoTestEnsureDebugScriptScopeInfoIndirectEvalTestVtable {
    pub destroy: unsafe fn(*mut DebugScopeInfoTestEnsureDebugScriptScopeInfoIndirectEvalTest),
    pub delete: unsafe fn(*mut DebugScopeInfoTestEnsureDebugScriptScopeInfoIndirectEvalTest),
    pub set_up: unsafe fn(*mut DebugScopeInfoTestEnsureDebugScriptScopeInfoIndirectEvalTest),
    pub tear_down: unsafe fn(*mut DebugScopeInfoTestEnsureDebugScriptScopeInfoIndirectEvalTest),
    pub test_body: unsafe fn(*mut DebugScopeInfoTestEnsureDebugScriptScopeInfoIndirectEvalTest),
    pub setup: unsafe fn(
        *mut DebugScopeInfoTestEnsureDebugScriptScopeInfoIndirectEvalTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEBUG_SCOPE_INFO_TEST_ENSURE_DEBUG_SCRIPT_SCOPE_INFO_INDIRECT_EVAL_TEST_VTABLE: rt::Const<(
    rt::VTable<DebugScopeInfoTestEnsureDebugScriptScopeInfoIndirectEvalTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DebugScopeInfoTestEnsureDebugScriptScopeInfoIndirectEvalTestVtable {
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
pub struct DebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalStrictCallerNoContextTest {
    pub base: DebugScopeInfoTest,
}

rt::derives!(DebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalStrictCallerNoContextTest, base: DebugScopeInfoTest);

impl DebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalStrictCallerNoContextTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        let inner = self.run_js_js_function(c"'use strict';\neval('function inner() { return 1; } inner;');".p());
        let eval_script = <DirectHandle<Script>>::with_object(
            cast::<Script, HeapObject, _, Tagged<Script>>(inner.shared().script()),
            self.isolate(),
        );
        expect_true!(
            eval_script.is_eval(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"eval_script->is_eval()",
            1169
        );
        expect_false!(
            eval_script.has_eval_from_scope_info(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"eval_script->has_eval_from_scope_info()",
            1170
        );
        self.isolate().debug().clear_script_scope_infos();
        expect_true!(
            self.isolate().debug().get_script_scope_info(eval_script).is_null(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"isolate()->debug()->GetScriptScopeInfo(eval_script).is_null()",
            1173
        );
        let info = ensure_debug_script_scope_info(self.isolate(), eval_script);
        assert_false!(
            info.base.is_null(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"info.is_null()",
            1177
        );
        let root_scope = DebugScriptScope::from_index(DirectHandle::from_handle(info), 0);
        expect_true!(
            root_scope.is_eval_scope(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"root_scope.is_eval_scope()",
            1180
        );
        expect_eq!(
            Ptr::to(&mut root_scope.language_mode()),
            Ptr::to(&mut LanguageMode::Strict),
            LanguageMode,
            LanguageMode,
            c"root_scope.language_mode()",
            c"LanguageMode::kStrict",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            1181
        );
        let cached_info = self.isolate().debug().get_script_scope_info(eval_script);
        assert_false!(
            cached_info.is_null(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"cached_info.is_null()",
            1184
        );
        expect_eq_2!(
            Ptr::to(&mut info.deref()),
            Ptr::to(&mut cached_info.deref()),
            Tagged<DebugScriptScopeInfo>,
            Tagged<DebugScriptScopeInfo>,
            c"*info",
            c"*cached_info",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            1185
        );
    }
}

pub static DEBUG_SCOPE_INFO_TEST_ENSURE_DEBUG_SCRIPT_SCOPE_INFO_DIRECT_EVAL_STRICT_CALLER_NO_CONTEXT_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_debug_scope_info_test_ensure_debug_script_scope_info_direct_eval_strict_caller_no_context_test_test_info()
 {
    *DEBUG_SCOPE_INFO_TEST_ENSURE_DEBUG_SCRIPT_SCOPE_INFO_DIRECT_EVAL_STRICT_CALLER_NO_CONTEXT_TEST_TEST_INFO
        .start()
        .m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DebugScopeInfoTest".p(), rt::zeroed!(allocator<i8>))).0), c"EnsureDebugScriptScopeInfo_DirectEval_StrictCallerNoContext".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1162)).0), get_type_id_debug_scope_info_test(), SuiteApiResolver::<DebugScopeInfoTest>::get_set_up_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 1162), SuiteApiResolver::<DebugScopeInfoTest>::get_tear_down_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 1162), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalStrictCallerNoContextTest>(TestFactoryImpl::<DebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalStrictCallerNoContextTest>::new_debug_scope_info_test_ensure_debug_script_scope_info_direct_eval_strict_caller_no_context_test())).0).release().cast())
    };
}

impl DebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalStrictCallerNoContextTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DebugScopeInfoTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            DEBUG_SCOPE_INFO_TEST_ENSURE_DEBUG_SCRIPT_SCOPE_INFO_DIRECT_EVAL_STRICT_CALLER_NO_CONTEXT_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DebugScopeInfoTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalStrictCallerNoContextTestVtable {
    pub destroy: unsafe fn(*mut DebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalStrictCallerNoContextTest),
    pub delete: unsafe fn(*mut DebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalStrictCallerNoContextTest),
    pub set_up: unsafe fn(*mut DebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalStrictCallerNoContextTest),
    pub tear_down: unsafe fn(*mut DebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalStrictCallerNoContextTest),
    pub test_body: unsafe fn(*mut DebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalStrictCallerNoContextTest),
    pub setup: unsafe fn(
        *mut DebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalStrictCallerNoContextTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEBUG_SCOPE_INFO_TEST_ENSURE_DEBUG_SCRIPT_SCOPE_INFO_DIRECT_EVAL_STRICT_CALLER_NO_CONTEXT_TEST_VTABLE:
    rt::Const<(rt::VTable<DebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalStrictCallerNoContextTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalStrictCallerNoContextTestVtable {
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
pub struct DebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalStrictFunctionNoContextTest {
    pub base: DebugScopeInfoTest,
}

rt::derives!(DebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalStrictFunctionNoContextTest, base: DebugScopeInfoTest);

impl DebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalStrictFunctionNoContextTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        let inner = self.run_js_js_function(c"function outer() {\n  'use strict';\n  return eval('function inner() { return 1; } inner;');\n}\nouter();".p());
        let eval_script = <DirectHandle<Script>>::with_object(
            cast::<Script, HeapObject, _, Tagged<Script>>(inner.shared().script()),
            self.isolate(),
        );
        expect_true!(
            eval_script.is_eval(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"eval_script->is_eval()",
            1199
        );
        self.isolate().debug().clear_script_scope_infos();
        expect_true!(
            self.isolate().debug().get_script_scope_info(eval_script).is_null(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"isolate()->debug()->GetScriptScopeInfo(eval_script).is_null()",
            1202
        );
        let info = ensure_debug_script_scope_info(self.isolate(), eval_script);
        assert_false!(
            info.base.is_null(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"info.is_null()",
            1206
        );
        let root_scope = DebugScriptScope::from_index(DirectHandle::from_handle(info), 0);
        expect_true!(
            root_scope.is_eval_scope(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"root_scope.is_eval_scope()",
            1209
        );
        expect_eq!(
            Ptr::to(&mut root_scope.language_mode()),
            Ptr::to(&mut LanguageMode::Strict),
            LanguageMode,
            LanguageMode,
            c"root_scope.language_mode()",
            c"LanguageMode::kStrict",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            1210
        );
        let cached_info = self.isolate().debug().get_script_scope_info(eval_script);
        assert_false!(
            cached_info.is_null(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"cached_info.is_null()",
            1213
        );
        expect_eq_2!(
            Ptr::to(&mut info.deref()),
            Ptr::to(&mut cached_info.deref()),
            Tagged<DebugScriptScopeInfo>,
            Tagged<DebugScriptScopeInfo>,
            c"*info",
            c"*cached_info",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            1214
        );
    }
}

pub static DEBUG_SCOPE_INFO_TEST_ENSURE_DEBUG_SCRIPT_SCOPE_INFO_DIRECT_EVAL_STRICT_FUNCTION_NO_CONTEXT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_debug_scope_info_test_ensure_debug_script_scope_info_direct_eval_strict_function_no_context_test_test_info()
 {
    *DEBUG_SCOPE_INFO_TEST_ENSURE_DEBUG_SCRIPT_SCOPE_INFO_DIRECT_EVAL_STRICT_FUNCTION_NO_CONTEXT_TEST_TEST_INFO
        .start()
        .m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DebugScopeInfoTest".p(), rt::zeroed!(allocator<i8>))).0), c"EnsureDebugScriptScopeInfo_DirectEval_StrictFunctionNoContext".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1189)).0), get_type_id_debug_scope_info_test(), SuiteApiResolver::<DebugScopeInfoTest>::get_set_up_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 1189), SuiteApiResolver::<DebugScopeInfoTest>::get_tear_down_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 1189), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalStrictFunctionNoContextTest>(TestFactoryImpl::<DebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalStrictFunctionNoContextTest>::new_debug_scope_info_test_ensure_debug_script_scope_info_direct_eval_strict_function_no_context_test())).0).release().cast())
    };
}

impl DebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalStrictFunctionNoContextTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DebugScopeInfoTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            DEBUG_SCOPE_INFO_TEST_ENSURE_DEBUG_SCRIPT_SCOPE_INFO_DIRECT_EVAL_STRICT_FUNCTION_NO_CONTEXT_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DebugScopeInfoTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalStrictFunctionNoContextTestVtable {
    pub destroy: unsafe fn(*mut DebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalStrictFunctionNoContextTest),
    pub delete: unsafe fn(*mut DebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalStrictFunctionNoContextTest),
    pub set_up: unsafe fn(*mut DebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalStrictFunctionNoContextTest),
    pub tear_down: unsafe fn(*mut DebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalStrictFunctionNoContextTest),
    pub test_body: unsafe fn(*mut DebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalStrictFunctionNoContextTest),
    pub setup: unsafe fn(
        *mut DebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalStrictFunctionNoContextTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEBUG_SCOPE_INFO_TEST_ENSURE_DEBUG_SCRIPT_SCOPE_INFO_DIRECT_EVAL_STRICT_FUNCTION_NO_CONTEXT_TEST_VTABLE:
    rt::Const<(rt::VTable<DebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalStrictFunctionNoContextTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalStrictFunctionNoContextTestVtable {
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
pub struct DebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalSloppyCallerSloppyEvalTest {
    pub base: DebugScopeInfoTest,
}

rt::derives!(DebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalSloppyCallerSloppyEvalTest, base: DebugScopeInfoTest);

impl DebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalSloppyCallerSloppyEvalTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        let inner = self.run_js_js_function(
            c"function outer() {\n  var x = 1;\n  return eval('function inner() { return x; } inner;');\n}\nouter();"
                .p(),
        );
        let eval_script = <DirectHandle<Script>>::with_object(
            cast::<Script, HeapObject, _, Tagged<Script>>(inner.shared().script()),
            self.isolate(),
        );
        expect_true!(
            eval_script.is_eval(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"eval_script->is_eval()",
            1228
        );
        self.isolate().debug().clear_script_scope_infos();
        expect_true!(
            self.isolate().debug().get_script_scope_info(eval_script).is_null(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"isolate()->debug()->GetScriptScopeInfo(eval_script).is_null()",
            1231
        );
        let info = ensure_debug_script_scope_info(self.isolate(), eval_script);
        assert_false!(
            info.base.is_null(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"info.is_null()",
            1235
        );
        let root_scope = DebugScriptScope::from_index(DirectHandle::from_handle(info), 0);
        expect_true!(
            root_scope.is_eval_scope(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"root_scope.is_eval_scope()",
            1238
        );
        expect_eq!(
            Ptr::to(&mut root_scope.language_mode()),
            Ptr::to(&mut LanguageMode::Sloppy),
            LanguageMode,
            LanguageMode,
            c"root_scope.language_mode()",
            c"LanguageMode::kSloppy",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            1239
        );
        let cached_info = self.isolate().debug().get_script_scope_info(eval_script);
        assert_false!(
            cached_info.is_null(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"cached_info.is_null()",
            1242
        );
        expect_eq_2!(
            Ptr::to(&mut info.deref()),
            Ptr::to(&mut cached_info.deref()),
            Tagged<DebugScriptScopeInfo>,
            Tagged<DebugScriptScopeInfo>,
            c"*info",
            c"*cached_info",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            1243
        );
    }
}

pub static DEBUG_SCOPE_INFO_TEST_ENSURE_DEBUG_SCRIPT_SCOPE_INFO_DIRECT_EVAL_SLOPPY_CALLER_SLOPPY_EVAL_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_debug_scope_info_test_ensure_debug_script_scope_info_direct_eval_sloppy_caller_sloppy_eval_test_test_info()
 {
    *DEBUG_SCOPE_INFO_TEST_ENSURE_DEBUG_SCRIPT_SCOPE_INFO_DIRECT_EVAL_SLOPPY_CALLER_SLOPPY_EVAL_TEST_TEST_INFO
        .start()
        .m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DebugScopeInfoTest".p(), rt::zeroed!(allocator<i8>))).0), c"EnsureDebugScriptScopeInfo_DirectEval_SloppyCallerSloppyEval".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1218)).0), get_type_id_debug_scope_info_test(), SuiteApiResolver::<DebugScopeInfoTest>::get_set_up_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 1218), SuiteApiResolver::<DebugScopeInfoTest>::get_tear_down_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 1218), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalSloppyCallerSloppyEvalTest>(TestFactoryImpl::<DebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalSloppyCallerSloppyEvalTest>::new_debug_scope_info_test_ensure_debug_script_scope_info_direct_eval_sloppy_caller_sloppy_eval_test())).0).release().cast())
    };
}

impl DebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalSloppyCallerSloppyEvalTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DebugScopeInfoTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            DEBUG_SCOPE_INFO_TEST_ENSURE_DEBUG_SCRIPT_SCOPE_INFO_DIRECT_EVAL_SLOPPY_CALLER_SLOPPY_EVAL_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DebugScopeInfoTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalSloppyCallerSloppyEvalTestVtable {
    pub destroy: unsafe fn(*mut DebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalSloppyCallerSloppyEvalTest),
    pub delete: unsafe fn(*mut DebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalSloppyCallerSloppyEvalTest),
    pub set_up: unsafe fn(*mut DebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalSloppyCallerSloppyEvalTest),
    pub tear_down: unsafe fn(*mut DebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalSloppyCallerSloppyEvalTest),
    pub test_body: unsafe fn(*mut DebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalSloppyCallerSloppyEvalTest),
    pub setup: unsafe fn(
        *mut DebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalSloppyCallerSloppyEvalTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEBUG_SCOPE_INFO_TEST_ENSURE_DEBUG_SCRIPT_SCOPE_INFO_DIRECT_EVAL_SLOPPY_CALLER_SLOPPY_EVAL_TEST_VTABLE:
    rt::Const<(rt::VTable<DebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalSloppyCallerSloppyEvalTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalSloppyCallerSloppyEvalTestVtable {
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
pub struct DebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalSloppyCallerStrictEvalTest {
    pub base: DebugScopeInfoTest,
}

rt::derives!(DebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalSloppyCallerStrictEvalTest, base: DebugScopeInfoTest);

impl DebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalSloppyCallerStrictEvalTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        let inner = self.run_js_js_function(c"function outer() {\n  var x = 1;\n  return eval('\"use strict\"; function inner() { return x; } inner;');\n}\nouter();".p());
        let eval_script = <DirectHandle<Script>>::with_object(
            cast::<Script, HeapObject, _, Tagged<Script>>(inner.shared().script()),
            self.isolate(),
        );
        expect_true!(
            eval_script.is_eval(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"eval_script->is_eval()",
            1258
        );
        self.isolate().debug().clear_script_scope_infos();
        expect_true!(
            self.isolate().debug().get_script_scope_info(eval_script).is_null(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"isolate()->debug()->GetScriptScopeInfo(eval_script).is_null()",
            1261
        );
        let info = ensure_debug_script_scope_info(self.isolate(), eval_script);
        assert_false!(
            info.base.is_null(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"info.is_null()",
            1265
        );
        let root_scope = DebugScriptScope::from_index(DirectHandle::from_handle(info), 0);
        expect_true!(
            root_scope.is_eval_scope(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"root_scope.is_eval_scope()",
            1268
        );
        expect_eq!(
            Ptr::to(&mut root_scope.language_mode()),
            Ptr::to(&mut LanguageMode::Strict),
            LanguageMode,
            LanguageMode,
            c"root_scope.language_mode()",
            c"LanguageMode::kStrict",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            1269
        );
        let cached_info = self.isolate().debug().get_script_scope_info(eval_script);
        assert_false!(
            cached_info.is_null(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"cached_info.is_null()",
            1272
        );
        expect_eq_2!(
            Ptr::to(&mut info.deref()),
            Ptr::to(&mut cached_info.deref()),
            Tagged<DebugScriptScopeInfo>,
            Tagged<DebugScriptScopeInfo>,
            c"*info",
            c"*cached_info",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            1273
        );
    }
}

pub static DEBUG_SCOPE_INFO_TEST_ENSURE_DEBUG_SCRIPT_SCOPE_INFO_DIRECT_EVAL_SLOPPY_CALLER_STRICT_EVAL_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_debug_scope_info_test_ensure_debug_script_scope_info_direct_eval_sloppy_caller_strict_eval_test_test_info()
 {
    *DEBUG_SCOPE_INFO_TEST_ENSURE_DEBUG_SCRIPT_SCOPE_INFO_DIRECT_EVAL_SLOPPY_CALLER_STRICT_EVAL_TEST_TEST_INFO
        .start()
        .m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DebugScopeInfoTest".p(), rt::zeroed!(allocator<i8>))).0), c"EnsureDebugScriptScopeInfo_DirectEval_SloppyCallerStrictEval".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1247)).0), get_type_id_debug_scope_info_test(), SuiteApiResolver::<DebugScopeInfoTest>::get_set_up_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 1247), SuiteApiResolver::<DebugScopeInfoTest>::get_tear_down_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 1247), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalSloppyCallerStrictEvalTest>(TestFactoryImpl::<DebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalSloppyCallerStrictEvalTest>::new_debug_scope_info_test_ensure_debug_script_scope_info_direct_eval_sloppy_caller_strict_eval_test())).0).release().cast())
    };
}

impl DebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalSloppyCallerStrictEvalTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DebugScopeInfoTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            DEBUG_SCOPE_INFO_TEST_ENSURE_DEBUG_SCRIPT_SCOPE_INFO_DIRECT_EVAL_SLOPPY_CALLER_STRICT_EVAL_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DebugScopeInfoTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalSloppyCallerStrictEvalTestVtable {
    pub destroy: unsafe fn(*mut DebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalSloppyCallerStrictEvalTest),
    pub delete: unsafe fn(*mut DebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalSloppyCallerStrictEvalTest),
    pub set_up: unsafe fn(*mut DebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalSloppyCallerStrictEvalTest),
    pub tear_down: unsafe fn(*mut DebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalSloppyCallerStrictEvalTest),
    pub test_body: unsafe fn(*mut DebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalSloppyCallerStrictEvalTest),
    pub setup: unsafe fn(
        *mut DebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalSloppyCallerStrictEvalTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEBUG_SCOPE_INFO_TEST_ENSURE_DEBUG_SCRIPT_SCOPE_INFO_DIRECT_EVAL_SLOPPY_CALLER_STRICT_EVAL_TEST_VTABLE:
    rt::Const<(rt::VTable<DebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalSloppyCallerStrictEvalTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalSloppyCallerStrictEvalTestVtable {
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
pub struct DebugScopeInfoTestEnsureDebugScriptScopeInfoIndirectEvalStrictBodyTest {
    pub base: DebugScopeInfoTest,
}

rt::derives!(DebugScopeInfoTestEnsureDebugScriptScopeInfoIndirectEvalStrictBodyTest, base: DebugScopeInfoTest);

impl DebugScopeInfoTestEnsureDebugScriptScopeInfoIndirectEvalStrictBodyTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        let indirect_fn = self.run_js_js_function(
            c"(0, eval)('\"use strict\"; function indirectInner() { return 1; } indirectInner;');".p(),
        );
        let eval_script = <DirectHandle<Script>>::with_object(
            cast::<Script, HeapObject, _, Tagged<Script>>(indirect_fn.shared().script()),
            self.isolate(),
        );
        expect_true!(
            eval_script.is_eval(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"eval_script->is_eval()",
            1283
        );
        self.isolate().debug().clear_script_scope_infos();
        expect_true!(
            self.isolate().debug().get_script_scope_info(eval_script).is_null(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"isolate()->debug()->GetScriptScopeInfo(eval_script).is_null()",
            1286
        );
        let info = ensure_debug_script_scope_info(self.isolate(), eval_script);
        assert_false!(
            info.base.is_null(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"info.is_null()",
            1290
        );
        let root_scope = DebugScriptScope::from_index(DirectHandle::from_handle(info), 0);
        expect_true!(
            root_scope.is_eval_scope(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"root_scope.is_eval_scope()",
            1293
        );
        expect_eq!(
            Ptr::to(&mut root_scope.language_mode()),
            Ptr::to(&mut LanguageMode::Strict),
            LanguageMode,
            LanguageMode,
            c"root_scope.language_mode()",
            c"LanguageMode::kStrict",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            1294
        );
        let cached_info = self.isolate().debug().get_script_scope_info(eval_script);
        assert_false!(
            cached_info.is_null(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"cached_info.is_null()",
            1297
        );
        expect_eq_2!(
            Ptr::to(&mut info.deref()),
            Ptr::to(&mut cached_info.deref()),
            Tagged<DebugScriptScopeInfo>,
            Tagged<DebugScriptScopeInfo>,
            c"*info",
            c"*cached_info",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            1298
        );
    }
}

pub static DEBUG_SCOPE_INFO_TEST_ENSURE_DEBUG_SCRIPT_SCOPE_INFO_INDIRECT_EVAL_STRICT_BODY_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_debug_scope_info_test_ensure_debug_script_scope_info_indirect_eval_strict_body_test_test_info() {
    *DEBUG_SCOPE_INFO_TEST_ENSURE_DEBUG_SCRIPT_SCOPE_INFO_INDIRECT_EVAL_STRICT_BODY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DebugScopeInfoTest".p(), rt::zeroed!(allocator<i8>))).0), c"EnsureDebugScriptScopeInfo_IndirectEval_StrictBody".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1276)).0), get_type_id_debug_scope_info_test(), SuiteApiResolver::<DebugScopeInfoTest>::get_set_up_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 1276), SuiteApiResolver::<DebugScopeInfoTest>::get_tear_down_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 1276), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDebugScopeInfoTestEnsureDebugScriptScopeInfoIndirectEvalStrictBodyTest>(TestFactoryImpl::<DebugScopeInfoTestEnsureDebugScriptScopeInfoIndirectEvalStrictBodyTest>::new_debug_scope_info_test_ensure_debug_script_scope_info_indirect_eval_strict_body_test())).0).release().cast())
    };
}

impl DebugScopeInfoTestEnsureDebugScriptScopeInfoIndirectEvalStrictBodyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DebugScopeInfoTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            DEBUG_SCOPE_INFO_TEST_ENSURE_DEBUG_SCRIPT_SCOPE_INFO_INDIRECT_EVAL_STRICT_BODY_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DebugScopeInfoTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugScopeInfoTestEnsureDebugScriptScopeInfoIndirectEvalStrictBodyTestVtable {
    pub destroy: unsafe fn(*mut DebugScopeInfoTestEnsureDebugScriptScopeInfoIndirectEvalStrictBodyTest),
    pub delete: unsafe fn(*mut DebugScopeInfoTestEnsureDebugScriptScopeInfoIndirectEvalStrictBodyTest),
    pub set_up: unsafe fn(*mut DebugScopeInfoTestEnsureDebugScriptScopeInfoIndirectEvalStrictBodyTest),
    pub tear_down: unsafe fn(*mut DebugScopeInfoTestEnsureDebugScriptScopeInfoIndirectEvalStrictBodyTest),
    pub test_body: unsafe fn(*mut DebugScopeInfoTestEnsureDebugScriptScopeInfoIndirectEvalStrictBodyTest),
    pub setup: unsafe fn(
        *mut DebugScopeInfoTestEnsureDebugScriptScopeInfoIndirectEvalStrictBodyTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEBUG_SCOPE_INFO_TEST_ENSURE_DEBUG_SCRIPT_SCOPE_INFO_INDIRECT_EVAL_STRICT_BODY_TEST_VTABLE: rt::Const<(
    rt::VTable<DebugScopeInfoTestEnsureDebugScriptScopeInfoIndirectEvalStrictBodyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DebugScopeInfoTestEnsureDebugScriptScopeInfoIndirectEvalStrictBodyTestVtable {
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
pub struct DebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalPostGCTest {
    pub base: DebugScopeInfoTest,
}

rt::derives!(DebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalPostGCTest, base: DebugScopeInfoTest);

impl DebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalPostGCTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        let inner = self.run_js_js_function(c"function outer() {\n  'use strict';\n  let outer_lexical = 42;\n  return eval('function inner() { return outer_lexical; } inner;');\n}\nouter();".p());
        let eval_script = <DirectHandle<Script>>::with_object(
            cast::<Script, HeapObject, _, Tagged<Script>>(inner.shared().script()),
            self.isolate(),
        );
        expect_true!(
            eval_script.is_eval(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"eval_script->is_eval()",
            1312
        );
        self.isolate().debug().clear_script_scope_infos();
        self.isolate().heap_mut().collect_all_garbage(
            GCFlags::from_flag_gc_flag(GCFlag::NoFlags),
            GarbageCollectionReason::Testing,
            NO_GC_CALLBACK_FLAGS,
            PerformHeapLimitCheck::new(true),
        );
        let info = ensure_debug_script_scope_info(self.isolate(), eval_script);
        assert_false!(
            info.base.is_null(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"info.is_null()",
            1320
        );
        let root_scope = DebugScriptScope::from_index(DirectHandle::from_handle(info), 0);
        expect_true!(
            root_scope.is_eval_scope(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"root_scope.is_eval_scope()",
            1323
        );
        expect_eq_2!(
            Ptr::to(&mut root_scope.language_mode()),
            Ptr::to(&mut LanguageMode::Strict),
            LanguageMode,
            LanguageMode,
            c"root_scope.language_mode()",
            c"LanguageMode::kStrict",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            1324
        );
    }
}

pub static DEBUG_SCOPE_INFO_TEST_ENSURE_DEBUG_SCRIPT_SCOPE_INFO_DIRECT_EVAL_POST_GC_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_debug_scope_info_test_ensure_debug_script_scope_info_direct_eval_post_gc_test_test_info() {
    *DEBUG_SCOPE_INFO_TEST_ENSURE_DEBUG_SCRIPT_SCOPE_INFO_DIRECT_EVAL_POST_GC_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DebugScopeInfoTest".p(), rt::zeroed!(allocator<i8>))).0), c"EnsureDebugScriptScopeInfo_DirectEval_PostGC".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1301)).0), get_type_id_debug_scope_info_test(), SuiteApiResolver::<DebugScopeInfoTest>::get_set_up_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 1301), SuiteApiResolver::<DebugScopeInfoTest>::get_tear_down_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 1301), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalPostGCTest>(TestFactoryImpl::<DebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalPostGCTest>::new_debug_scope_info_test_ensure_debug_script_scope_info_direct_eval_post_gc_test())).0).release().cast())
    };
}

impl DebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalPostGCTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DebugScopeInfoTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEBUG_SCOPE_INFO_TEST_ENSURE_DEBUG_SCRIPT_SCOPE_INFO_DIRECT_EVAL_POST_GC_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DebugScopeInfoTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalPostGCTestVtable {
    pub destroy: unsafe fn(*mut DebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalPostGCTest),
    pub delete: unsafe fn(*mut DebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalPostGCTest),
    pub set_up: unsafe fn(*mut DebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalPostGCTest),
    pub tear_down: unsafe fn(*mut DebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalPostGCTest),
    pub test_body: unsafe fn(*mut DebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalPostGCTest),
    pub setup: unsafe fn(
        *mut DebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalPostGCTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEBUG_SCOPE_INFO_TEST_ENSURE_DEBUG_SCRIPT_SCOPE_INFO_DIRECT_EVAL_POST_GC_TEST_VTABLE: rt::Const<(
    rt::VTable<DebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalPostGCTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DebugScopeInfoTestEnsureDebugScriptScopeInfoDirectEvalPostGCTestVtable {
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
pub struct DebugScopeInfoTestEnsureDebugScriptScopeInfoWrappedScriptTest {
    pub base: DebugScopeInfoTest,
}

rt::derives!(DebugScopeInfoTestEnsureDebugScriptScopeInfoWrappedScriptTest, base: DebugScopeInfoTest);

impl DebugScopeInfoTestEnsureDebugScriptScopeInfoWrappedScriptTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(v8_local_handle::HandleScope::new(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        rt::scoped!(
            ScriptCompilerSource,
            script_source = ScriptCompilerSource::new(
                TestWithIsolate::new_string(self, c"let wrapped_x = 10; return wrapped_x;".p()),
                Ptr::null(),
                Ptr::null()
            )
        );
        let fun = Ptr::to(&mut ScriptCompiler::compile_function(
            TestWithContext::context(self),
            script_source.p(),
            0,
            Ptr::null(),
            0,
            Ptr::null(),
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
        ))
        .to_local_checked();
        let function =
            cast::<JSFunction, JSReceiver, _, Handle_2<JSFunction>>(Utils::open_handle_function(fun.deref()));
        let script = <DirectHandle<Script>>::with_object(
            cast::<Script, HeapObject, _, Tagged<Script>>(function.shared().script()),
            self.isolate(),
        );
        expect_true!(
            script.is_wrapped(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"script->is_wrapped()",
            1337
        );
        self.isolate().debug().clear_script_scope_infos();
        expect_true!(
            self.isolate().debug().get_script_scope_info(script).is_null(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"isolate()->debug()->GetScriptScopeInfo(script).is_null()",
            1340
        );
        let info = ensure_debug_script_scope_info(self.isolate(), script);
        assert_false!(
            info.base.is_null(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"info.is_null()",
            1344
        );
        let root_scope = DebugScriptScope::from_index(DirectHandle::from_handle(info), 0);
        expect_true!(
            root_scope.is_eval_scope(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"root_scope.is_eval_scope()",
            1347
        );
        expect_eq!(
            Ptr::to(&mut root_scope.language_mode()),
            Ptr::to(&mut LanguageMode::Sloppy),
            LanguageMode,
            LanguageMode,
            c"root_scope.language_mode()",
            c"LanguageMode::kSloppy",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            1348
        );
        let inner_scope = root_scope.first_child();
        assert_true!(
            inner_scope.base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"inner_scope.has_value()",
            1351
        );
        expect_true!(
            inner_scope.arrow_mut_2().is_function_scope(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"inner_scope->is_function_scope()",
            1352
        );
        expect_eq!(
            Ptr::to(&mut inner_scope.arrow_mut_2().language_mode()),
            Ptr::to(&mut LanguageMode::Sloppy),
            LanguageMode,
            LanguageMode,
            c"inner_scope->language_mode()",
            c"LanguageMode::kSloppy",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            1353
        );
        let cached_info = self.isolate().debug().get_script_scope_info(script);
        assert_false!(
            cached_info.is_null(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"cached_info.is_null()",
            1356
        );
        expect_eq_2!(
            Ptr::to(&mut info.deref()),
            Ptr::to(&mut cached_info.deref()),
            Tagged<DebugScriptScopeInfo>,
            Tagged<DebugScriptScopeInfo>,
            c"*info",
            c"*cached_info",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            1357
        );
    }
}

pub static DEBUG_SCOPE_INFO_TEST_ENSURE_DEBUG_SCRIPT_SCOPE_INFO_WRAPPED_SCRIPT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_debug_scope_info_test_ensure_debug_script_scope_info_wrapped_script_test_test_info() {
    *DEBUG_SCOPE_INFO_TEST_ENSURE_DEBUG_SCRIPT_SCOPE_INFO_WRAPPED_SCRIPT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DebugScopeInfoTest".p(), rt::zeroed!(allocator<i8>))).0), c"EnsureDebugScriptScopeInfo_WrappedScript".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1327)).0), get_type_id_debug_scope_info_test(), SuiteApiResolver::<DebugScopeInfoTest>::get_set_up_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 1327), SuiteApiResolver::<DebugScopeInfoTest>::get_tear_down_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 1327), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDebugScopeInfoTestEnsureDebugScriptScopeInfoWrappedScriptTest>(TestFactoryImpl::<DebugScopeInfoTestEnsureDebugScriptScopeInfoWrappedScriptTest>::new_debug_scope_info_test_ensure_debug_script_scope_info_wrapped_script_test())).0).release().cast())
    };
}

impl DebugScopeInfoTestEnsureDebugScriptScopeInfoWrappedScriptTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DebugScopeInfoTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEBUG_SCOPE_INFO_TEST_ENSURE_DEBUG_SCRIPT_SCOPE_INFO_WRAPPED_SCRIPT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DebugScopeInfoTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugScopeInfoTestEnsureDebugScriptScopeInfoWrappedScriptTestVtable {
    pub destroy: unsafe fn(*mut DebugScopeInfoTestEnsureDebugScriptScopeInfoWrappedScriptTest),
    pub delete: unsafe fn(*mut DebugScopeInfoTestEnsureDebugScriptScopeInfoWrappedScriptTest),
    pub set_up: unsafe fn(*mut DebugScopeInfoTestEnsureDebugScriptScopeInfoWrappedScriptTest),
    pub tear_down: unsafe fn(*mut DebugScopeInfoTestEnsureDebugScriptScopeInfoWrappedScriptTest),
    pub test_body: unsafe fn(*mut DebugScopeInfoTestEnsureDebugScriptScopeInfoWrappedScriptTest),
    pub setup: unsafe fn(
        *mut DebugScopeInfoTestEnsureDebugScriptScopeInfoWrappedScriptTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEBUG_SCOPE_INFO_TEST_ENSURE_DEBUG_SCRIPT_SCOPE_INFO_WRAPPED_SCRIPT_TEST_VTABLE: rt::Const<(
    rt::VTable<DebugScopeInfoTestEnsureDebugScriptScopeInfoWrappedScriptTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DebugScopeInfoTestEnsureDebugScriptScopeInfoWrappedScriptTestVtable {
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
pub struct DebugScopeInfoTestEnsureDebugScriptScopeInfoWrappedScriptStrictModeTest {
    pub base: DebugScopeInfoTest,
}

rt::derives!(DebugScopeInfoTestEnsureDebugScriptScopeInfoWrappedScriptStrictModeTest, base: DebugScopeInfoTest);

impl DebugScopeInfoTestEnsureDebugScriptScopeInfoWrappedScriptStrictModeTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(v8_local_handle::HandleScope::new(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        rt::scoped!(
            ScriptCompilerSource,
            script_source = ScriptCompilerSource::new(
                TestWithIsolate::new_string(self, c"'use strict'; let wrapped_x = 10; return wrapped_x;".p()),
                Ptr::null(),
                Ptr::null()
            )
        );
        let fun = Ptr::to(&mut ScriptCompiler::compile_function(
            TestWithContext::context(self),
            script_source.p(),
            0,
            Ptr::null(),
            0,
            Ptr::null(),
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
        ))
        .to_local_checked();
        let function =
            cast::<JSFunction, JSReceiver, _, Handle_2<JSFunction>>(Utils::open_handle_function(fun.deref()));
        let script = <DirectHandle<Script>>::with_object(
            cast::<Script, HeapObject, _, Tagged<Script>>(function.shared().script()),
            self.isolate(),
        );
        expect_true!(
            script.is_wrapped(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"script->is_wrapped()",
            1371
        );
        self.isolate().debug().clear_script_scope_infos();
        expect_true!(
            self.isolate().debug().get_script_scope_info(script).is_null(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"isolate()->debug()->GetScriptScopeInfo(script).is_null()",
            1374
        );
        let info = ensure_debug_script_scope_info(self.isolate(), script);
        assert_false!(
            info.base.is_null(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"info.is_null()",
            1378
        );
        // The outer wrapper declaration scope (eval scope) is always sloppy mode.
        let root_scope = DebugScriptScope::from_index(DirectHandle::from_handle(info), 0);
        expect_true!(
            root_scope.is_eval_scope(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"root_scope.is_eval_scope()",
            1382
        );
        expect_eq!(
            Ptr::to(&mut root_scope.language_mode()),
            Ptr::to(&mut LanguageMode::Sloppy),
            LanguageMode,
            LanguageMode,
            c"root_scope.language_mode()",
            c"LanguageMode::kSloppy",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            1383
        );
        // The inner wrapped function inherits the 'use strict' directive.
        let inner_scope = root_scope.first_child();
        assert_true!(
            inner_scope.base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"inner_scope.has_value()",
            1387
        );
        expect_true!(
            inner_scope.arrow_mut_2().is_function_scope(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"inner_scope->is_function_scope()",
            1388
        );
        expect_eq!(
            Ptr::to(&mut inner_scope.arrow_mut_2().language_mode()),
            Ptr::to(&mut LanguageMode::Strict),
            LanguageMode,
            LanguageMode,
            c"inner_scope->language_mode()",
            c"LanguageMode::kStrict",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            1389
        );
        let cached_info = self.isolate().debug().get_script_scope_info(script);
        assert_false!(
            cached_info.is_null(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"cached_info.is_null()",
            1392
        );
        expect_eq_2!(
            Ptr::to(&mut info.deref()),
            Ptr::to(&mut cached_info.deref()),
            Tagged<DebugScriptScopeInfo>,
            Tagged<DebugScriptScopeInfo>,
            c"*info",
            c"*cached_info",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            1393
        );
    }
}

pub static DEBUG_SCOPE_INFO_TEST_ENSURE_DEBUG_SCRIPT_SCOPE_INFO_WRAPPED_SCRIPT_STRICT_MODE_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_debug_scope_info_test_ensure_debug_script_scope_info_wrapped_script_strict_mode_test_test_info() {
    *DEBUG_SCOPE_INFO_TEST_ENSURE_DEBUG_SCRIPT_SCOPE_INFO_WRAPPED_SCRIPT_STRICT_MODE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DebugScopeInfoTest".p(), rt::zeroed!(allocator<i8>))).0), c"EnsureDebugScriptScopeInfo_WrappedScript_StrictMode".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1361)).0), get_type_id_debug_scope_info_test(), SuiteApiResolver::<DebugScopeInfoTest>::get_set_up_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 1361), SuiteApiResolver::<DebugScopeInfoTest>::get_tear_down_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 1361), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDebugScopeInfoTestEnsureDebugScriptScopeInfoWrappedScriptStrictModeTest>(TestFactoryImpl::<DebugScopeInfoTestEnsureDebugScriptScopeInfoWrappedScriptStrictModeTest>::new_debug_scope_info_test_ensure_debug_script_scope_info_wrapped_script_strict_mode_test())).0).release().cast())
    };
}

impl DebugScopeInfoTestEnsureDebugScriptScopeInfoWrappedScriptStrictModeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DebugScopeInfoTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            DEBUG_SCOPE_INFO_TEST_ENSURE_DEBUG_SCRIPT_SCOPE_INFO_WRAPPED_SCRIPT_STRICT_MODE_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DebugScopeInfoTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugScopeInfoTestEnsureDebugScriptScopeInfoWrappedScriptStrictModeTestVtable {
    pub destroy: unsafe fn(*mut DebugScopeInfoTestEnsureDebugScriptScopeInfoWrappedScriptStrictModeTest),
    pub delete: unsafe fn(*mut DebugScopeInfoTestEnsureDebugScriptScopeInfoWrappedScriptStrictModeTest),
    pub set_up: unsafe fn(*mut DebugScopeInfoTestEnsureDebugScriptScopeInfoWrappedScriptStrictModeTest),
    pub tear_down: unsafe fn(*mut DebugScopeInfoTestEnsureDebugScriptScopeInfoWrappedScriptStrictModeTest),
    pub test_body: unsafe fn(*mut DebugScopeInfoTestEnsureDebugScriptScopeInfoWrappedScriptStrictModeTest),
    pub setup: unsafe fn(
        *mut DebugScopeInfoTestEnsureDebugScriptScopeInfoWrappedScriptStrictModeTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEBUG_SCOPE_INFO_TEST_ENSURE_DEBUG_SCRIPT_SCOPE_INFO_WRAPPED_SCRIPT_STRICT_MODE_TEST_VTABLE: rt::Const<(
    rt::VTable<DebugScopeInfoTestEnsureDebugScriptScopeInfoWrappedScriptStrictModeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DebugScopeInfoTestEnsureDebugScriptScopeInfoWrappedScriptStrictModeTestVtable {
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
pub struct DebugScopeInfoTestEnsureDebugScriptScopeInfoWrappedScriptContextExtensionTest {
    pub base: DebugScopeInfoTest,
}

rt::derives!(DebugScopeInfoTestEnsureDebugScriptScopeInfoWrappedScriptContextExtensionTest, base: DebugScopeInfoTest);

impl DebugScopeInfoTestEnsureDebugScriptScopeInfoWrappedScriptContextExtensionTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(v8_local_handle::HandleScope::new(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        self.run_js(c"var ext_obj = {x: 42};".p());
        let mut ext = rt::room!([Local<Object>; 1]);
        rt::construct_array(ext.p().cast::<Local<Object>>(), rt::len(ext.p()), |e_1| *e_1.m() = Local::<Object>::new());
        ext[0] = Local::<Object>::cast(
            Ptr::to(&mut TestWithContext::context(self).global().get(
                TestWithContext::context(self),
                Local::from_local(TestWithIsolate::new_string(self, c"ext_obj".p())),
            ))
            .to_local_checked(),
        );
        rt::scoped!(
            ScriptCompilerSource,
            script_source = ScriptCompilerSource::new(
                TestWithIsolate::new_string(self, c"let local_y = 100; return x + local_y;".p()),
                Ptr::null(),
                Ptr::null()
            )
        );
        let fun = Ptr::to(&mut ScriptCompiler::compile_function(
            TestWithContext::context(self),
            script_source.p(),
            0,
            Ptr::null(),
            1,
            ext.p().cast(),
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
        ))
        .to_local_checked();
        let function =
            cast::<JSFunction, JSReceiver, _, Handle_2<JSFunction>>(Utils::open_handle_function(fun.deref()));
        let script = <DirectHandle<Script>>::with_object(
            cast::<Script, HeapObject, _, Tagged<Script>>(function.shared().script()),
            self.isolate(),
        );
        expect_true!(
            script.is_wrapped(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"script->is_wrapped()",
            1415
        );
        let fn_context = <DirectHandle<Context>>::with_object(function.context(), self.isolate());
        expect_false!(
            is_native_context_heap_object(fn_context.deref().base),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"IsNativeContext(*fn_context)",
            1418
        );
        // Verify runtime execution resolves `x` from the context extension.
        let call_result = Ptr::to(&mut fun.call(
            TestWithContext::context(self),
            Local::from_local_object(TestWithContext::context(self).global()),
            0,
            Ptr::null(),
        ))
        .to_local_checked();
        expect_eq!(
            Ptr::to(&mut 142),
            Ptr::to(&mut call_result.int32_value(TestWithContext::context(self)).to_checked()),
            i32,
            i32,
            c"142",
            c"call_result->Int32Value(context()).ToChecked()",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            1423
        );
        self.isolate().debug().clear_script_scope_infos();
        expect_true!(
            self.isolate().debug().get_script_scope_info(script).is_null(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"isolate()->debug()->GetScriptScopeInfo(script).is_null()",
            1426
        );
        // Reparsing does not require the runtime context extension; it faithfully
        // extracts internal AST scope topology and local variables without it.
        let info = ensure_debug_script_scope_info(self.isolate(), script);
        assert_false!(
            info.base.is_null(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"info.is_null()",
            1432
        );
        let root_scope = DebugScriptScope::from_index(DirectHandle::from_handle(info), 0);
        expect_true!(
            root_scope.is_eval_scope(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"root_scope.is_eval_scope()",
            1435
        );
        expect_eq!(
            Ptr::to(&mut root_scope.language_mode()),
            Ptr::to(&mut LanguageMode::Sloppy),
            LanguageMode,
            LanguageMode,
            c"root_scope.language_mode()",
            c"LanguageMode::kSloppy",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            1436
        );
        let inner_scope = root_scope.first_child();
        assert_true!(
            inner_scope.base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"inner_scope.has_value()",
            1439
        );
        expect_true!(
            inner_scope.arrow_mut_2().is_function_scope(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"inner_scope->is_function_scope()",
            1440
        );
        expect_eq!(
            Ptr::to(&mut inner_scope.arrow_mut_2().language_mode()),
            Ptr::to(&mut LanguageMode::Sloppy),
            LanguageMode,
            LanguageMode,
            c"inner_scope->language_mode()",
            c"LanguageMode::kSloppy",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            1441
        );
        let cached_info = self.isolate().debug().get_script_scope_info(script);
        assert_false!(
            cached_info.is_null(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"cached_info.is_null()",
            1444
        );
        expect_eq_2!(
            Ptr::to(&mut info.deref()),
            Ptr::to(&mut cached_info.deref()),
            Tagged<DebugScriptScopeInfo>,
            Tagged<DebugScriptScopeInfo>,
            c"*info",
            c"*cached_info",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            1445
        );
    }
}

pub static DEBUG_SCOPE_INFO_TEST_ENSURE_DEBUG_SCRIPT_SCOPE_INFO_WRAPPED_SCRIPT_CONTEXT_EXTENSION_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_debug_scope_info_test_ensure_debug_script_scope_info_wrapped_script_context_extension_test_test_info()
 {
    *DEBUG_SCOPE_INFO_TEST_ENSURE_DEBUG_SCRIPT_SCOPE_INFO_WRAPPED_SCRIPT_CONTEXT_EXTENSION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DebugScopeInfoTest".p(), rt::zeroed!(allocator<i8>))).0), c"EnsureDebugScriptScopeInfo_WrappedScript_ContextExtension".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1397)).0), get_type_id_debug_scope_info_test(), SuiteApiResolver::<DebugScopeInfoTest>::get_set_up_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 1397), SuiteApiResolver::<DebugScopeInfoTest>::get_tear_down_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 1397), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDebugScopeInfoTestEnsureDebugScriptScopeInfoWrappedScriptContextExtensionTest>(TestFactoryImpl::<DebugScopeInfoTestEnsureDebugScriptScopeInfoWrappedScriptContextExtensionTest>::new_debug_scope_info_test_ensure_debug_script_scope_info_wrapped_script_context_extension_test())).0).release().cast())
    };
}

impl DebugScopeInfoTestEnsureDebugScriptScopeInfoWrappedScriptContextExtensionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DebugScopeInfoTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            DEBUG_SCOPE_INFO_TEST_ENSURE_DEBUG_SCRIPT_SCOPE_INFO_WRAPPED_SCRIPT_CONTEXT_EXTENSION_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DebugScopeInfoTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugScopeInfoTestEnsureDebugScriptScopeInfoWrappedScriptContextExtensionTestVtable {
    pub destroy: unsafe fn(*mut DebugScopeInfoTestEnsureDebugScriptScopeInfoWrappedScriptContextExtensionTest),
    pub delete: unsafe fn(*mut DebugScopeInfoTestEnsureDebugScriptScopeInfoWrappedScriptContextExtensionTest),
    pub set_up: unsafe fn(*mut DebugScopeInfoTestEnsureDebugScriptScopeInfoWrappedScriptContextExtensionTest),
    pub tear_down: unsafe fn(*mut DebugScopeInfoTestEnsureDebugScriptScopeInfoWrappedScriptContextExtensionTest),
    pub test_body: unsafe fn(*mut DebugScopeInfoTestEnsureDebugScriptScopeInfoWrappedScriptContextExtensionTest),
    pub setup: unsafe fn(
        *mut DebugScopeInfoTestEnsureDebugScriptScopeInfoWrappedScriptContextExtensionTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEBUG_SCOPE_INFO_TEST_ENSURE_DEBUG_SCRIPT_SCOPE_INFO_WRAPPED_SCRIPT_CONTEXT_EXTENSION_TEST_VTABLE:
    rt::Const<(rt::VTable<DebugScopeInfoTestEnsureDebugScriptScopeInfoWrappedScriptContextExtensionTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DebugScopeInfoTestEnsureDebugScriptScopeInfoWrappedScriptContextExtensionTestVtable {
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
pub struct DebugScopeInfoTestEnsureDebugScriptScopeInfoCacheMissDefaultArgsTest {
    pub base: DebugScopeInfoTest,
}

rt::derives!(DebugScopeInfoTestEnsureDebugScriptScopeInfoCacheMissDefaultArgsTest, base: DebugScopeInfoTest);

impl DebugScopeInfoTestEnsureDebugScriptScopeInfoCacheMissDefaultArgsTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        let foo =
            self.run_js_js_function(c"function foo() { let a = 1; function bar() { return a; } return bar; } foo;".p());
        let script = <DirectHandle<Script>>::with_object(
            cast::<Script, HeapObject, _, Tagged<Script>>(foo.shared().script()),
            self.isolate(),
        );
        // Verify on regular script without any handles.
        self.isolate().debug().clear_script_scope_infos();
        expect_true!(
            self.isolate().debug().get_script_scope_info(script).is_null(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"isolate()->debug()->GetScriptScopeInfo(script).is_null()",
            1457
        );
        let info = ensure_debug_script_scope_info(self.isolate(), script);
        assert_false!(
            info.base.is_null(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"info.is_null()",
            1461
        );
        let cached_info = self.isolate().debug().get_script_scope_info(script);
        assert_false!(
            cached_info.is_null(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"cached_info.is_null()",
            1464
        );
        expect_eq!(
            Ptr::to(&mut info.deref()),
            Ptr::to(&mut cached_info.deref()),
            Tagged<DebugScriptScopeInfo>,
            Tagged<DebugScriptScopeInfo>,
            c"*info",
            c"*cached_info",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            1465
        );
        // Also verify cache miss with default args on direct eval script.
        let inner = self.run_js_js_function(c"function outer() {\n  'use strict';\n  let outer_lexical = 42;\n  return eval('function inner() { return outer_lexical; } inner;');\n}\nouter();".p());
        let eval_script = <DirectHandle<Script>>::with_object(
            cast::<Script, HeapObject, _, Tagged<Script>>(inner.shared().script()),
            self.isolate(),
        );
        expect_true!(
            eval_script.is_eval(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"eval_script->is_eval()",
            1477
        );
        self.isolate().debug().clear_script_scope_infos();
        expect_true!(
            self.isolate().debug().get_script_scope_info(eval_script).is_null(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"isolate()->debug()->GetScriptScopeInfo(eval_script).is_null()",
            1480
        );
        let eval_info = ensure_debug_script_scope_info(self.isolate(), eval_script);
        assert_false!(
            eval_info.base.is_null(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"eval_info.is_null()",
            1484
        );
        let root_scope = DebugScriptScope::from_index(DirectHandle::from_handle(eval_info), 0);
        expect_true!(
            root_scope.is_eval_scope(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"root_scope.is_eval_scope()",
            1487
        );
        expect_eq_2!(
            Ptr::to(&mut root_scope.language_mode()),
            Ptr::to(&mut LanguageMode::Strict),
            LanguageMode,
            LanguageMode,
            c"root_scope.language_mode()",
            c"LanguageMode::kStrict",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            1488
        );
    }
}

pub static DEBUG_SCOPE_INFO_TEST_ENSURE_DEBUG_SCRIPT_SCOPE_INFO_CACHE_MISS_DEFAULT_ARGS_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_debug_scope_info_test_ensure_debug_script_scope_info_cache_miss_default_args_test_test_info() {
    *DEBUG_SCOPE_INFO_TEST_ENSURE_DEBUG_SCRIPT_SCOPE_INFO_CACHE_MISS_DEFAULT_ARGS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DebugScopeInfoTest".p(), rt::zeroed!(allocator<i8>))).0), c"EnsureDebugScriptScopeInfo_CacheMissDefaultArgs".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1448)).0), get_type_id_debug_scope_info_test(), SuiteApiResolver::<DebugScopeInfoTest>::get_set_up_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 1448), SuiteApiResolver::<DebugScopeInfoTest>::get_tear_down_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 1448), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDebugScopeInfoTestEnsureDebugScriptScopeInfoCacheMissDefaultArgsTest>(TestFactoryImpl::<DebugScopeInfoTestEnsureDebugScriptScopeInfoCacheMissDefaultArgsTest>::new_debug_scope_info_test_ensure_debug_script_scope_info_cache_miss_default_args_test())).0).release().cast())
    };
}

impl DebugScopeInfoTestEnsureDebugScriptScopeInfoCacheMissDefaultArgsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DebugScopeInfoTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            DEBUG_SCOPE_INFO_TEST_ENSURE_DEBUG_SCRIPT_SCOPE_INFO_CACHE_MISS_DEFAULT_ARGS_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DebugScopeInfoTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugScopeInfoTestEnsureDebugScriptScopeInfoCacheMissDefaultArgsTestVtable {
    pub destroy: unsafe fn(*mut DebugScopeInfoTestEnsureDebugScriptScopeInfoCacheMissDefaultArgsTest),
    pub delete: unsafe fn(*mut DebugScopeInfoTestEnsureDebugScriptScopeInfoCacheMissDefaultArgsTest),
    pub set_up: unsafe fn(*mut DebugScopeInfoTestEnsureDebugScriptScopeInfoCacheMissDefaultArgsTest),
    pub tear_down: unsafe fn(*mut DebugScopeInfoTestEnsureDebugScriptScopeInfoCacheMissDefaultArgsTest),
    pub test_body: unsafe fn(*mut DebugScopeInfoTestEnsureDebugScriptScopeInfoCacheMissDefaultArgsTest),
    pub setup: unsafe fn(
        *mut DebugScopeInfoTestEnsureDebugScriptScopeInfoCacheMissDefaultArgsTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEBUG_SCOPE_INFO_TEST_ENSURE_DEBUG_SCRIPT_SCOPE_INFO_CACHE_MISS_DEFAULT_ARGS_TEST_VTABLE: rt::Const<(
    rt::VTable<DebugScopeInfoTestEnsureDebugScriptScopeInfoCacheMissDefaultArgsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DebugScopeInfoTestEnsureDebugScriptScopeInfoCacheMissDefaultArgsTestVtable {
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
pub struct DebugScopeInfoTestEnsureDebugScriptScopeInfoFunctionConstructorTest {
    pub base: DebugScopeInfoTest,
}

rt::derives!(DebugScopeInfoTestEnsureDebugScriptScopeInfoFunctionConstructorTest, base: DebugScopeInfoTest);

impl DebugScopeInfoTestEnsureDebugScriptScopeInfoFunctionConstructorTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        let fun = self.run_js_js_function(c"new Function('a', 'let b = 2; return a + b;');".p());
        let script = <DirectHandle<Script>>::with_object(
            cast::<Script, HeapObject, _, Tagged<Script>>(fun.shared().script()),
            self.isolate(),
        );
        expect_eq!(
            Ptr::to(&mut script.compilation_kind()),
            Ptr::to(&mut CompilationKind::FunctionConstructor),
            CompilationKind,
            CompilationKind,
            c"script->compilation_kind()",
            c"Script::CompilationKind::kFunctionConstructor",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            1497
        );
        self.isolate().debug().clear_script_scope_infos();
        expect_true!(
            self.isolate().debug().get_script_scope_info(script).is_null(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"isolate()->debug()->GetScriptScopeInfo(script).is_null()",
            1500
        );
        let info = ensure_debug_script_scope_info(self.isolate(), script);
        assert_false!(
            info.base.is_null(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"info.is_null()",
            1504
        );
        let root_scope = DebugScriptScope::from_index(DirectHandle::from_handle(info), 0);
        expect_true!(
            root_scope.is_eval_scope(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"root_scope.is_eval_scope()",
            1507
        );
        let cached_info = self.isolate().debug().get_script_scope_info(script);
        assert_false!(
            cached_info.is_null(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"cached_info.is_null()",
            1510
        );
        expect_eq_2!(
            Ptr::to(&mut info.deref()),
            Ptr::to(&mut cached_info.deref()),
            Tagged<DebugScriptScopeInfo>,
            Tagged<DebugScriptScopeInfo>,
            c"*info",
            c"*cached_info",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            1511
        );
    }
}

pub static DEBUG_SCOPE_INFO_TEST_ENSURE_DEBUG_SCRIPT_SCOPE_INFO_FUNCTION_CONSTRUCTOR_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_debug_scope_info_test_ensure_debug_script_scope_info_function_constructor_test_test_info() {
    *DEBUG_SCOPE_INFO_TEST_ENSURE_DEBUG_SCRIPT_SCOPE_INFO_FUNCTION_CONSTRUCTOR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DebugScopeInfoTest".p(), rt::zeroed!(allocator<i8>))).0), c"EnsureDebugScriptScopeInfo_FunctionConstructor".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1491)).0), get_type_id_debug_scope_info_test(), SuiteApiResolver::<DebugScopeInfoTest>::get_set_up_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 1491), SuiteApiResolver::<DebugScopeInfoTest>::get_tear_down_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 1491), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDebugScopeInfoTestEnsureDebugScriptScopeInfoFunctionConstructorTest>(TestFactoryImpl::<DebugScopeInfoTestEnsureDebugScriptScopeInfoFunctionConstructorTest>::new_debug_scope_info_test_ensure_debug_script_scope_info_function_constructor_test())).0).release().cast())
    };
}

impl DebugScopeInfoTestEnsureDebugScriptScopeInfoFunctionConstructorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DebugScopeInfoTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEBUG_SCOPE_INFO_TEST_ENSURE_DEBUG_SCRIPT_SCOPE_INFO_FUNCTION_CONSTRUCTOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DebugScopeInfoTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugScopeInfoTestEnsureDebugScriptScopeInfoFunctionConstructorTestVtable {
    pub destroy: unsafe fn(*mut DebugScopeInfoTestEnsureDebugScriptScopeInfoFunctionConstructorTest),
    pub delete: unsafe fn(*mut DebugScopeInfoTestEnsureDebugScriptScopeInfoFunctionConstructorTest),
    pub set_up: unsafe fn(*mut DebugScopeInfoTestEnsureDebugScriptScopeInfoFunctionConstructorTest),
    pub tear_down: unsafe fn(*mut DebugScopeInfoTestEnsureDebugScriptScopeInfoFunctionConstructorTest),
    pub test_body: unsafe fn(*mut DebugScopeInfoTestEnsureDebugScriptScopeInfoFunctionConstructorTest),
    pub setup: unsafe fn(
        *mut DebugScopeInfoTestEnsureDebugScriptScopeInfoFunctionConstructorTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEBUG_SCOPE_INFO_TEST_ENSURE_DEBUG_SCRIPT_SCOPE_INFO_FUNCTION_CONSTRUCTOR_TEST_VTABLE: rt::Const<(
    rt::VTable<DebugScopeInfoTestEnsureDebugScriptScopeInfoFunctionConstructorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DebugScopeInfoTestEnsureDebugScriptScopeInfoFunctionConstructorTestVtable {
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
pub struct DebugScopeInfoTestEnsureDebugScriptScopeInfoModuleTest {
    pub base: DebugScopeInfoTest,
}

rt::derives!(DebugScopeInfoTestEnsureDebugScriptScopeInfoModuleTest, base: DebugScopeInfoTest);

impl DebugScopeInfoTestEnsureDebugScriptScopeInfoModuleTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(v8_local_handle::HandleScope::new(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        // is_module
        rt::local!(
            origin = ScriptOrigin::construct(
                Local::from_local(TestWithIsolate::new_string(self, c"module.js".p())),
                0,
                0,
                false,
                -1,
                Local::new(),
                false,
                false,
                true,
                Local::new()
            )
        );
        rt::scoped!(
            ScriptCompilerSource,
            script_source = ScriptCompilerSource::with_origin(
                TestWithIsolate::new_string(
                    self,
                    c"let module_x = 42;\nexport function getX() { return module_x; }".p()
                ),
                origin,
                Ptr::null(),
                Ptr::null()
            )
        );
        let module = Ptr::to(&mut ScriptCompiler::compile_module(
            WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            script_source.p(),
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
        ))
        .to_local_checked();
        let sfi = <DirectHandle<SharedFunctionInfo>>::from_handle(Utils::open_handle_unbound_module_script(
            module.get_unbound_module_script().deref(),
        ));
        let script = <DirectHandle<Script>>::with_object(
            cast::<Script, HeapObject, _, Tagged<Script>>(sfi.script()),
            self.isolate(),
        );
        expect_true!(
            script.origin_options().is_module(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"script->origin_options().IsModule()",
            1529
        );
        self.isolate().debug().clear_script_scope_infos();
        expect_true!(
            self.isolate().debug().get_script_scope_info(script).is_null(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"isolate()->debug()->GetScriptScopeInfo(script).is_null()",
            1532
        );
        let info = ensure_debug_script_scope_info(self.isolate(), script);
        assert_false!(
            info.base.is_null(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"info.is_null()",
            1536
        );
        let root_scope = DebugScriptScope::from_index(DirectHandle::from_handle(info), 0);
        expect_true!(
            root_scope.is_module_scope(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"root_scope.is_module_scope()",
            1539
        );
        expect_eq!(
            Ptr::to(&mut root_scope.language_mode()),
            Ptr::to(&mut LanguageMode::Strict),
            LanguageMode,
            LanguageMode,
            c"root_scope.language_mode()",
            c"LanguageMode::kStrict",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            1540
        );
        let inner_scope = root_scope.first_child();
        assert_true!(
            inner_scope.base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"inner_scope.has_value()",
            1543
        );
        expect_true!(
            inner_scope.arrow_mut_2().is_function_scope(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"inner_scope->is_function_scope()",
            1544
        );
        expect_eq!(
            Ptr::to(&mut inner_scope.arrow_mut_2().language_mode()),
            Ptr::to(&mut LanguageMode::Strict),
            LanguageMode,
            LanguageMode,
            c"inner_scope->language_mode()",
            c"LanguageMode::kStrict",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            1545
        );
        let cached_info = self.isolate().debug().get_script_scope_info(script);
        assert_false!(
            cached_info.is_null(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"cached_info.is_null()",
            1548
        );
        expect_eq_2!(
            Ptr::to(&mut info.deref()),
            Ptr::to(&mut cached_info.deref()),
            Tagged<DebugScriptScopeInfo>,
            Tagged<DebugScriptScopeInfo>,
            c"*info",
            c"*cached_info",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            1549
        );
    }
}

pub static DEBUG_SCOPE_INFO_TEST_ENSURE_DEBUG_SCRIPT_SCOPE_INFO_MODULE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_debug_scope_info_test_ensure_debug_script_scope_info_module_test_test_info() {
    *DEBUG_SCOPE_INFO_TEST_ENSURE_DEBUG_SCRIPT_SCOPE_INFO_MODULE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DebugScopeInfoTest".p(), rt::zeroed!(allocator<i8>))).0), c"EnsureDebugScriptScopeInfo_Module".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1514)).0), get_type_id_debug_scope_info_test(), SuiteApiResolver::<DebugScopeInfoTest>::get_set_up_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 1514), SuiteApiResolver::<DebugScopeInfoTest>::get_tear_down_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 1514), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDebugScopeInfoTestEnsureDebugScriptScopeInfoModuleTest>(TestFactoryImpl::<DebugScopeInfoTestEnsureDebugScriptScopeInfoModuleTest>::new_debug_scope_info_test_ensure_debug_script_scope_info_module_test())).0).release().cast())
    };
}

impl DebugScopeInfoTestEnsureDebugScriptScopeInfoModuleTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DebugScopeInfoTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEBUG_SCOPE_INFO_TEST_ENSURE_DEBUG_SCRIPT_SCOPE_INFO_MODULE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DebugScopeInfoTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugScopeInfoTestEnsureDebugScriptScopeInfoModuleTestVtable {
    pub destroy: unsafe fn(*mut DebugScopeInfoTestEnsureDebugScriptScopeInfoModuleTest),
    pub delete: unsafe fn(*mut DebugScopeInfoTestEnsureDebugScriptScopeInfoModuleTest),
    pub set_up: unsafe fn(*mut DebugScopeInfoTestEnsureDebugScriptScopeInfoModuleTest),
    pub tear_down: unsafe fn(*mut DebugScopeInfoTestEnsureDebugScriptScopeInfoModuleTest),
    pub test_body: unsafe fn(*mut DebugScopeInfoTestEnsureDebugScriptScopeInfoModuleTest),
    pub setup:
        unsafe fn(*mut DebugScopeInfoTestEnsureDebugScriptScopeInfoModuleTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEBUG_SCOPE_INFO_TEST_ENSURE_DEBUG_SCRIPT_SCOPE_INFO_MODULE_TEST_VTABLE: rt::Const<(
    rt::VTable<DebugScopeInfoTestEnsureDebugScriptScopeInfoModuleTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DebugScopeInfoTestEnsureDebugScriptScopeInfoModuleTestVtable {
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

/// Collects the AST scopes rooted at `scope` in the same DFS pre-order that
/// serialize_debug_script_scope_info() uses, so that an index into the result
/// matches the scope index in the serialized DebugScriptScopeInfo.
pub unsafe fn collect_scopes_in_pre_order_with_scopes(
    scope: Ptr<Scope>,
    scopes: Ptr<vector<Ptr<Scope>, allocator<Ptr<Scope>>>>,
) {
    scopes.push_back_copy(scope);
    let mut inner = scope.inner_scope();
    while !inner.is_null() {
        collect_scopes_in_pre_order_with_scopes(inner, scopes);
        inner = inner.sibling();
    }
}

pub unsafe fn collect_scopes_in_pre_order(ret: Ptr<vector<Ptr<Scope>, allocator<Ptr<Scope>>>>, scope: Ptr<Scope>) {
    *ret.m() = vector::new();
    let _scopes = rt::guard(ret);
    collect_scopes_in_pre_order_with_scopes(scope, ret);
    core::mem::forget(_scopes);
}

pub unsafe fn find_first_scope_of_type(
    info: DirectHandle<DebugScriptScopeInfo>,
    type_: ScopeType,
) -> optional_3<DebugScriptScope> {
    let mut i: i32 = 0;
    while i < debug_script_scope_count(info.deref()) {
        let scope = DebugScriptScope::from_index(info, i);
        if scope.scope_type() == type_ {
            return optional_3::from_value(scope);
        }
        i += 1;
    }
    optional_3::from_nullopt_t(NULLOPT)
}

/// Returns the source position of `needle` in `source`, so that tests can spell
/// out break positions as source snippets instead of magic numbers.
pub unsafe fn position_of(source: Ptr<i8>, needle: Ptr<i8>) -> i32 {
    let haystack = string_view::from_value(source);
    let position = haystack.find_str_2(needle, 0);
    check_ne!(position, c"position != std::string_view::npos");
    position as i32
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugScopeInfoTestContainsPositionTest {
    pub base: DebugScopeInfoTest,
}

rt::derives!(DebugScopeInfoTestContainsPositionTest, base: DebugScopeInfoTest);

impl DebugScopeInfoTestContainsPositionTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        rt::scoped!(ParsedScript, parsed = self.parse_and_serialize(c"function foo() { let a = 1; }".p()));
        let foo = DebugScriptScope::from_index(DirectHandle::from_handle(parsed.scope_info), 1);
        assert_true!(
            foo.is_function_scope(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"foo.is_function_scope()",
            1595
        );
        let start = foo.start_position();
        let end = foo.end_position();
        expect_false!(
            foo.contains_position(start.wrapping_sub(1), true),
            c"foo.ContainsPosition(start - 1, true)",
            1600
        );
        expect_false!(foo.contains_position(start, true), c"foo.ContainsPosition(start, true)", 1601);
        expect_true!(
            foo.contains_position(start.wrapping_add(1), true),
            c"foo.ContainsPosition(start + 1, true)",
            1602
        );
        expect_true!(foo.contains_position(end.wrapping_sub(1), true), c"foo.ContainsPosition(end - 1, true)", 1603);
        expect_false!(foo.contains_position(end, true), c"foo.ContainsPosition(end, true)", 1604);
        expect_false!(foo.contains_position(end.wrapping_add(1), true), c"foo.ContainsPosition(end + 1, true)", 1605);
        // As long as the closure scope hasn't been found the end position is
        // inclusive, because nested arrow functions can share it.
        expect_true!(foo.contains_position(end, false), c"foo.ContainsPosition(end, false)", 1609);
        expect_false_2!(
            foo.contains_position(end.wrapping_add(1), false),
            c"foo.ContainsPosition(end + 1, false)",
            1610
        );
    }
}

pub static DEBUG_SCOPE_INFO_TEST_CONTAINS_POSITION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_debug_scope_info_test_contains_position_test_test_info() {
    *DEBUG_SCOPE_INFO_TEST_CONTAINS_POSITION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DebugScopeInfoTest".p(), rt::zeroed!(allocator<i8>))).0), c"ContainsPosition".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1591)).0), get_type_id_debug_scope_info_test(), SuiteApiResolver::<DebugScopeInfoTest>::get_set_up_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 1591), SuiteApiResolver::<DebugScopeInfoTest>::get_tear_down_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 1591), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDebugScopeInfoTestContainsPositionTest>(TestFactoryImpl::<DebugScopeInfoTestContainsPositionTest>::new_debug_scope_info_test_contains_position_test())).0).release().cast())
    };
}

impl DebugScopeInfoTestContainsPositionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DebugScopeInfoTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEBUG_SCOPE_INFO_TEST_CONTAINS_POSITION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DebugScopeInfoTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugScopeInfoTestContainsPositionTestVtable {
    pub destroy: unsafe fn(*mut DebugScopeInfoTestContainsPositionTest),
    pub delete: unsafe fn(*mut DebugScopeInfoTestContainsPositionTest),
    pub set_up: unsafe fn(*mut DebugScopeInfoTestContainsPositionTest),
    pub tear_down: unsafe fn(*mut DebugScopeInfoTestContainsPositionTest),
    pub test_body: unsafe fn(*mut DebugScopeInfoTestContainsPositionTest),
    pub setup: unsafe fn(*mut DebugScopeInfoTestContainsPositionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEBUG_SCOPE_INFO_TEST_CONTAINS_POSITION_TEST_VTABLE: rt::Const<(
    rt::VTable<DebugScopeInfoTestContainsPositionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DebugScopeInfoTestContainsPositionTestVtable {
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
pub struct DebugScopeInfoTestContainsPositionClassScopeIncludesStartTest {
    pub base: DebugScopeInfoTest,
}

rt::derives!(DebugScopeInfoTestContainsPositionClassScopeIncludesStartTest, base: DebugScopeInfoTest);

impl DebugScopeInfoTestContainsPositionClassScopeIncludesStartTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        rt::scoped!(ParsedScript, parsed = self.parse_and_serialize(c"class C { x = 1; }".p()));
        let class_scope =
            find_first_scope_of_type(DirectHandle::from_handle(parsed.scope_info), ScopeType::CLASS_SCOPE);
        assert_true!(
            class_scope.base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"class_scope.has_value()",
            1618
        );
        // The source position points at Token::Class while the class context is
        // already pushed, so the start position has to be part of the scope.
        expect_true!(
            class_scope.arrow_mut_2().contains_position(class_scope.arrow_mut_2().start_position(), true),
            c"class_scope->ContainsPosition(class_scope->start_position(), true)",
            1623
        );
        expect_false_2!(
            class_scope
                .arrow_mut_2()
                .contains_position(class_scope.arrow_mut_2().start_position().wrapping_sub(1), true),
            c"class_scope->ContainsPosition(class_scope->start_position() - 1, true)",
            1625
        );
    }
}

pub static DEBUG_SCOPE_INFO_TEST_CONTAINS_POSITION_CLASS_SCOPE_INCLUDES_START_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_debug_scope_info_test_contains_position_class_scope_includes_start_test_test_info() {
    *DEBUG_SCOPE_INFO_TEST_CONTAINS_POSITION_CLASS_SCOPE_INCLUDES_START_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DebugScopeInfoTest".p(), rt::zeroed!(allocator<i8>))).0), c"ContainsPositionClassScopeIncludesStart".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1613)).0), get_type_id_debug_scope_info_test(), SuiteApiResolver::<DebugScopeInfoTest>::get_set_up_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 1613), SuiteApiResolver::<DebugScopeInfoTest>::get_tear_down_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 1613), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDebugScopeInfoTestContainsPositionClassScopeIncludesStartTest>(TestFactoryImpl::<DebugScopeInfoTestContainsPositionClassScopeIncludesStartTest>::new_debug_scope_info_test_contains_position_class_scope_includes_start_test())).0).release().cast())
    };
}

impl DebugScopeInfoTestContainsPositionClassScopeIncludesStartTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DebugScopeInfoTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEBUG_SCOPE_INFO_TEST_CONTAINS_POSITION_CLASS_SCOPE_INCLUDES_START_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DebugScopeInfoTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugScopeInfoTestContainsPositionClassScopeIncludesStartTestVtable {
    pub destroy: unsafe fn(*mut DebugScopeInfoTestContainsPositionClassScopeIncludesStartTest),
    pub delete: unsafe fn(*mut DebugScopeInfoTestContainsPositionClassScopeIncludesStartTest),
    pub set_up: unsafe fn(*mut DebugScopeInfoTestContainsPositionClassScopeIncludesStartTest),
    pub tear_down: unsafe fn(*mut DebugScopeInfoTestContainsPositionClassScopeIncludesStartTest),
    pub test_body: unsafe fn(*mut DebugScopeInfoTestContainsPositionClassScopeIncludesStartTest),
    pub setup: unsafe fn(
        *mut DebugScopeInfoTestContainsPositionClassScopeIncludesStartTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEBUG_SCOPE_INFO_TEST_CONTAINS_POSITION_CLASS_SCOPE_INCLUDES_START_TEST_VTABLE: rt::Const<(
    rt::VTable<DebugScopeInfoTestContainsPositionClassScopeIncludesStartTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DebugScopeInfoTestContainsPositionClassScopeIncludesStartTestVtable {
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
pub struct DebugScopeInfoTestContainsPositionWithScopeIncludesStartTest {
    pub base: DebugScopeInfoTest,
}

rt::derives!(DebugScopeInfoTestContainsPositionWithScopeIncludesStartTest, base: DebugScopeInfoTest);

impl DebugScopeInfoTestContainsPositionWithScopeIncludesStartTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        rt::scoped!(ParsedScript, parsed = self.parse_and_serialize(c"with ({}) { let a = 1; }".p()));
        let with_scope = find_first_scope_of_type(DirectHandle::from_handle(parsed.scope_info), ScopeType::WITH_SCOPE);
        assert_true!(
            with_scope.base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"with_scope.has_value()",
            1633
        );
        expect_true!(
            with_scope.arrow_mut_2().contains_position(with_scope.arrow_mut_2().start_position(), true),
            c"with_scope->ContainsPosition(with_scope->start_position(), true)",
            1636
        );
        expect_false_2!(
            with_scope.arrow_mut_2().contains_position(with_scope.arrow_mut_2().start_position().wrapping_sub(1), true),
            c"with_scope->ContainsPosition(with_scope->start_position() - 1, true)",
            1638
        );
    }
}

pub static DEBUG_SCOPE_INFO_TEST_CONTAINS_POSITION_WITH_SCOPE_INCLUDES_START_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_debug_scope_info_test_contains_position_with_scope_includes_start_test_test_info() {
    *DEBUG_SCOPE_INFO_TEST_CONTAINS_POSITION_WITH_SCOPE_INCLUDES_START_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DebugScopeInfoTest".p(), rt::zeroed!(allocator<i8>))).0), c"ContainsPositionWithScopeIncludesStart".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1628)).0), get_type_id_debug_scope_info_test(), SuiteApiResolver::<DebugScopeInfoTest>::get_set_up_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 1628), SuiteApiResolver::<DebugScopeInfoTest>::get_tear_down_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 1628), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDebugScopeInfoTestContainsPositionWithScopeIncludesStartTest>(TestFactoryImpl::<DebugScopeInfoTestContainsPositionWithScopeIncludesStartTest>::new_debug_scope_info_test_contains_position_with_scope_includes_start_test())).0).release().cast())
    };
}

impl DebugScopeInfoTestContainsPositionWithScopeIncludesStartTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DebugScopeInfoTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEBUG_SCOPE_INFO_TEST_CONTAINS_POSITION_WITH_SCOPE_INCLUDES_START_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DebugScopeInfoTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugScopeInfoTestContainsPositionWithScopeIncludesStartTestVtable {
    pub destroy: unsafe fn(*mut DebugScopeInfoTestContainsPositionWithScopeIncludesStartTest),
    pub delete: unsafe fn(*mut DebugScopeInfoTestContainsPositionWithScopeIncludesStartTest),
    pub set_up: unsafe fn(*mut DebugScopeInfoTestContainsPositionWithScopeIncludesStartTest),
    pub tear_down: unsafe fn(*mut DebugScopeInfoTestContainsPositionWithScopeIncludesStartTest),
    pub test_body: unsafe fn(*mut DebugScopeInfoTestContainsPositionWithScopeIncludesStartTest),
    pub setup: unsafe fn(
        *mut DebugScopeInfoTestContainsPositionWithScopeIncludesStartTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEBUG_SCOPE_INFO_TEST_CONTAINS_POSITION_WITH_SCOPE_INCLUDES_START_TEST_VTABLE: rt::Const<(
    rt::VTable<DebugScopeInfoTestContainsPositionWithScopeIncludesStartTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DebugScopeInfoTestContainsPositionWithScopeIncludesStartTestVtable {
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
pub struct DebugScopeInfoTestFindClosureScopeForFunctionTest {
    pub base: DebugScopeInfoTest,
}

rt::derives!(DebugScopeInfoTestFindClosureScopeForFunctionTest, base: DebugScopeInfoTest);

impl DebugScopeInfoTestFindClosureScopeForFunctionTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        rt::scoped!(ParsedScript, parsed = self.parse_and_serialize(c"function foo() { let a = 1; }".p()));
        let info = <DirectHandle<DebugScriptScopeInfo>>::from_handle(parsed.scope_info);
        rt::object!(
            vector<Ptr<Scope>, allocator<Ptr<Scope>>>,
            ast_scopes = collect_scopes_in_pre_order(parsed.script_scope().cast())
        );
        assert_eq!(
            Ptr::to(&mut ast_scopes.size()),
            Ptr::to(&mut 2),
            usize,
            u32,
            c"ast_scopes.size()",
            c"2u",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            1648
        );
        let foo = *ast_scopes.index_mut(1);
        assert_true!(
            foo.is_function_scope(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"foo->is_function_scope()",
            1650
        );
        let found = find_closure_scope_i32(info, foo.start_position(), foo.end_position(), foo.scope_type());
        assert_true!(
            found.base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"found.has_value()",
            1654
        );
        expect_eq!(
            Ptr::to(&mut found.arrow_mut_2().scope_index()),
            Ptr::to(&mut 1),
            i32,
            i32,
            c"found->scope_index()",
            c"1",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            1655
        );
        expect_eq!(
            Ptr::to(&mut found.arrow_mut_2().start_position()),
            Ptr::to(&mut foo.start_position()),
            i32,
            i32,
            c"found->start_position()",
            c"foo->start_position()",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            1656
        );
        expect_eq!(
            Ptr::to(&mut found.arrow_mut_2().end_position()),
            Ptr::to(&mut foo.end_position()),
            i32,
            i32,
            c"found->end_position()",
            c"foo->end_position()",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            1657
        );
        expect_eq_2!(
            Ptr::to(&mut found.arrow_mut_2().scope_type()),
            Ptr::to(&mut ScopeType::FUNCTION_SCOPE),
            ScopeType,
            ScopeType,
            c"found->scope_type()",
            c"ScopeType::FUNCTION_SCOPE",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            1658
        );
    }
}

pub static DEBUG_SCOPE_INFO_TEST_FIND_CLOSURE_SCOPE_FOR_FUNCTION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_debug_scope_info_test_find_closure_scope_for_function_test_test_info() {
    *DEBUG_SCOPE_INFO_TEST_FIND_CLOSURE_SCOPE_FOR_FUNCTION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DebugScopeInfoTest".p(), rt::zeroed!(allocator<i8>))).0), c"FindClosureScopeForFunction".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1641)).0), get_type_id_debug_scope_info_test(), SuiteApiResolver::<DebugScopeInfoTest>::get_set_up_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 1641), SuiteApiResolver::<DebugScopeInfoTest>::get_tear_down_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 1641), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDebugScopeInfoTestFindClosureScopeForFunctionTest>(TestFactoryImpl::<DebugScopeInfoTestFindClosureScopeForFunctionTest>::new_debug_scope_info_test_find_closure_scope_for_function_test())).0).release().cast())
    };
}

impl DebugScopeInfoTestFindClosureScopeForFunctionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DebugScopeInfoTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEBUG_SCOPE_INFO_TEST_FIND_CLOSURE_SCOPE_FOR_FUNCTION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DebugScopeInfoTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugScopeInfoTestFindClosureScopeForFunctionTestVtable {
    pub destroy: unsafe fn(*mut DebugScopeInfoTestFindClosureScopeForFunctionTest),
    pub delete: unsafe fn(*mut DebugScopeInfoTestFindClosureScopeForFunctionTest),
    pub set_up: unsafe fn(*mut DebugScopeInfoTestFindClosureScopeForFunctionTest),
    pub tear_down: unsafe fn(*mut DebugScopeInfoTestFindClosureScopeForFunctionTest),
    pub test_body: unsafe fn(*mut DebugScopeInfoTestFindClosureScopeForFunctionTest),
    pub setup: unsafe fn(*mut DebugScopeInfoTestFindClosureScopeForFunctionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEBUG_SCOPE_INFO_TEST_FIND_CLOSURE_SCOPE_FOR_FUNCTION_TEST_VTABLE: rt::Const<(
    rt::VTable<DebugScopeInfoTestFindClosureScopeForFunctionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DebugScopeInfoTestFindClosureScopeForFunctionTestVtable {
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
pub struct DebugScopeInfoTestFindClosureScopeForScriptScopeTest {
    pub base: DebugScopeInfoTest,
}

rt::derives!(DebugScopeInfoTestFindClosureScopeForScriptScopeTest, base: DebugScopeInfoTest);

impl DebugScopeInfoTestFindClosureScopeForScriptScopeTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        rt::scoped!(ParsedScript, parsed = self.parse_and_serialize(c"let a = 1;".p()));
        let info = <DirectHandle<DebugScriptScopeInfo>>::from_handle(parsed.scope_info);
        let root = DebugScriptScope::from_index(info, 0);
        let found = find_closure_scope_i32(info, root.start_position(), root.end_position(), ScopeType::SCRIPT_SCOPE);
        assert_true!(
            found.base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"found.has_value()",
            1670
        );
        expect_eq_2!(
            Ptr::to(&mut found.arrow_mut_2().scope_index()),
            Ptr::to(&mut 0),
            i32,
            i32,
            c"found->scope_index()",
            c"0",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            1671
        );
    }
}

pub static DEBUG_SCOPE_INFO_TEST_FIND_CLOSURE_SCOPE_FOR_SCRIPT_SCOPE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_debug_scope_info_test_find_closure_scope_for_script_scope_test_test_info() {
    *DEBUG_SCOPE_INFO_TEST_FIND_CLOSURE_SCOPE_FOR_SCRIPT_SCOPE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DebugScopeInfoTest".p(), rt::zeroed!(allocator<i8>))).0), c"FindClosureScopeForScriptScope".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1661)).0), get_type_id_debug_scope_info_test(), SuiteApiResolver::<DebugScopeInfoTest>::get_set_up_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 1661), SuiteApiResolver::<DebugScopeInfoTest>::get_tear_down_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 1661), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDebugScopeInfoTestFindClosureScopeForScriptScopeTest>(TestFactoryImpl::<DebugScopeInfoTestFindClosureScopeForScriptScopeTest>::new_debug_scope_info_test_find_closure_scope_for_script_scope_test())).0).release().cast())
    };
}

impl DebugScopeInfoTestFindClosureScopeForScriptScopeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DebugScopeInfoTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEBUG_SCOPE_INFO_TEST_FIND_CLOSURE_SCOPE_FOR_SCRIPT_SCOPE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DebugScopeInfoTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugScopeInfoTestFindClosureScopeForScriptScopeTestVtable {
    pub destroy: unsafe fn(*mut DebugScopeInfoTestFindClosureScopeForScriptScopeTest),
    pub delete: unsafe fn(*mut DebugScopeInfoTestFindClosureScopeForScriptScopeTest),
    pub set_up: unsafe fn(*mut DebugScopeInfoTestFindClosureScopeForScriptScopeTest),
    pub tear_down: unsafe fn(*mut DebugScopeInfoTestFindClosureScopeForScriptScopeTest),
    pub test_body: unsafe fn(*mut DebugScopeInfoTestFindClosureScopeForScriptScopeTest),
    pub setup:
        unsafe fn(*mut DebugScopeInfoTestFindClosureScopeForScriptScopeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEBUG_SCOPE_INFO_TEST_FIND_CLOSURE_SCOPE_FOR_SCRIPT_SCOPE_TEST_VTABLE: rt::Const<(
    rt::VTable<DebugScopeInfoTestFindClosureScopeForScriptScopeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DebugScopeInfoTestFindClosureScopeForScriptScopeTestVtable {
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
pub struct DebugScopeInfoTestFindClosureScopeDistinguishesScopeTypesTest {
    pub base: DebugScopeInfoTest,
}

rt::derives!(DebugScopeInfoTestFindClosureScopeDistinguishesScopeTypesTest, base: DebugScopeInfoTest);

impl DebugScopeInfoTestFindClosureScopeDistinguishesScopeTypesTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        // A class declaration that spans the whole script gives the class scope the
        // exact same positions as the script scope, so the scope type is the only
        // thing that tells the two apart.
        rt::scoped!(ParsedScript, parsed = self.parse_and_serialize(c"class C { x = 1; }".p()));
        let info = <DirectHandle<DebugScriptScopeInfo>>::from_handle(parsed.scope_info);
        let script_scope = DebugScriptScope::from_index(info, 0);
        let class_scope = DebugScriptScope::from_index(info, 1);
        assert_true!(
            script_scope.is_script_scope(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"script_scope.is_script_scope()",
            1684
        );
        assert_true!(
            class_scope.is_class_scope(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"class_scope.is_class_scope()",
            1685
        );
        assert_eq!(
            Ptr::to(&mut script_scope.start_position()),
            Ptr::to(&mut class_scope.start_position()),
            i32,
            i32,
            c"script_scope.start_position()",
            c"class_scope.start_position()",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            1686
        );
        assert_eq!(
            Ptr::to(&mut script_scope.end_position()),
            Ptr::to(&mut class_scope.end_position()),
            i32,
            i32,
            c"script_scope.end_position()",
            c"class_scope.end_position()",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            1687
        );
        let found_script = find_closure_scope_i32(
            info,
            script_scope.start_position(),
            script_scope.end_position(),
            ScopeType::SCRIPT_SCOPE,
        );
        assert_true!(
            found_script.base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"found_script.has_value()",
            1692
        );
        expect_eq!(
            Ptr::to(&mut found_script.arrow_mut_2().scope_index()),
            Ptr::to(&mut 0),
            i32,
            i32,
            c"found_script->scope_index()",
            c"0",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            1693
        );
        let found_class = find_closure_scope_i32(
            info,
            class_scope.start_position(),
            class_scope.end_position(),
            ScopeType::CLASS_SCOPE,
        );
        assert_true!(
            found_class.base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"found_class.has_value()",
            1698
        );
        expect_eq_2!(
            Ptr::to(&mut found_class.arrow_mut_2().scope_index()),
            Ptr::to(&mut 1),
            i32,
            i32,
            c"found_class->scope_index()",
            c"1",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            1699
        );
    }
}

pub static DEBUG_SCOPE_INFO_TEST_FIND_CLOSURE_SCOPE_DISTINGUISHES_SCOPE_TYPES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_debug_scope_info_test_find_closure_scope_distinguishes_scope_types_test_test_info() {
    *DEBUG_SCOPE_INFO_TEST_FIND_CLOSURE_SCOPE_DISTINGUISHES_SCOPE_TYPES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DebugScopeInfoTest".p(), rt::zeroed!(allocator<i8>))).0), c"FindClosureScopeDistinguishesScopeTypes".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1674)).0), get_type_id_debug_scope_info_test(), SuiteApiResolver::<DebugScopeInfoTest>::get_set_up_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 1674), SuiteApiResolver::<DebugScopeInfoTest>::get_tear_down_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 1674), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDebugScopeInfoTestFindClosureScopeDistinguishesScopeTypesTest>(TestFactoryImpl::<DebugScopeInfoTestFindClosureScopeDistinguishesScopeTypesTest>::new_debug_scope_info_test_find_closure_scope_distinguishes_scope_types_test())).0).release().cast())
    };
}

impl DebugScopeInfoTestFindClosureScopeDistinguishesScopeTypesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DebugScopeInfoTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEBUG_SCOPE_INFO_TEST_FIND_CLOSURE_SCOPE_DISTINGUISHES_SCOPE_TYPES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DebugScopeInfoTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugScopeInfoTestFindClosureScopeDistinguishesScopeTypesTestVtable {
    pub destroy: unsafe fn(*mut DebugScopeInfoTestFindClosureScopeDistinguishesScopeTypesTest),
    pub delete: unsafe fn(*mut DebugScopeInfoTestFindClosureScopeDistinguishesScopeTypesTest),
    pub set_up: unsafe fn(*mut DebugScopeInfoTestFindClosureScopeDistinguishesScopeTypesTest),
    pub tear_down: unsafe fn(*mut DebugScopeInfoTestFindClosureScopeDistinguishesScopeTypesTest),
    pub test_body: unsafe fn(*mut DebugScopeInfoTestFindClosureScopeDistinguishesScopeTypesTest),
    pub setup: unsafe fn(
        *mut DebugScopeInfoTestFindClosureScopeDistinguishesScopeTypesTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEBUG_SCOPE_INFO_TEST_FIND_CLOSURE_SCOPE_DISTINGUISHES_SCOPE_TYPES_TEST_VTABLE: rt::Const<(
    rt::VTable<DebugScopeInfoTestFindClosureScopeDistinguishesScopeTypesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DebugScopeInfoTestFindClosureScopeDistinguishesScopeTypesTestVtable {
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
pub struct DebugScopeInfoTestFindClosureScopeNestedArrowFunctionsTest {
    pub base: DebugScopeInfoTest,
}

rt::derives!(DebugScopeInfoTestFindClosureScopeNestedArrowFunctionsTest, base: DebugScopeInfoTest);

impl DebugScopeInfoTestFindClosureScopeNestedArrowFunctionsTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        // Both arrow functions end at the same position.
        rt::scoped!(ParsedScript, parsed = self.parse_and_serialize(c"const f = a => b => a + b;".p()));
        let info = <DirectHandle<DebugScriptScopeInfo>>::from_handle(parsed.scope_info);
        rt::object!(
            vector<Ptr<Scope>, allocator<Ptr<Scope>>>,
            ast_scopes = collect_scopes_in_pre_order(parsed.script_scope().cast())
        );
        assert_eq!(
            Ptr::to(&mut ast_scopes.size()),
            Ptr::to(&mut 3),
            usize,
            u32,
            c"ast_scopes.size()",
            c"3u",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            1710
        );
        let outer_arrow = *ast_scopes.index_mut(1);
        let inner_arrow = *ast_scopes.index_mut(2);
        assert_true!(
            outer_arrow.is_function_scope(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"outer_arrow->is_function_scope()",
            1713
        );
        assert_true!(
            inner_arrow.is_function_scope(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"inner_arrow->is_function_scope()",
            1714
        );
        assert_eq!(
            Ptr::to(&mut outer_arrow.end_position()),
            Ptr::to(&mut inner_arrow.end_position()),
            i32,
            i32,
            c"outer_arrow->end_position()",
            c"inner_arrow->end_position()",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            1715
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_i32(c"outer_arrow->start_position()".p(), c"inner_arrow->start_position()".p(), Ptr::to(&mut outer_arrow.start_position()), Ptr::to(&mut inner_arrow.start_position())));
            if !gtest_ar.to_bool() {
                {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(),
                            1716,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
                return;
            }
        }
        let found_outer = find_closure_scope_i32(
            info,
            outer_arrow.start_position(),
            outer_arrow.end_position(),
            ScopeType::FUNCTION_SCOPE,
        );
        assert_true!(
            found_outer.base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"found_outer.has_value()",
            1721
        );
        expect_eq!(
            Ptr::to(&mut found_outer.arrow_mut_2().scope_index()),
            Ptr::to(&mut 1),
            i32,
            i32,
            c"found_outer->scope_index()",
            c"1",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            1722
        );
        let found_inner = find_closure_scope_i32(
            info,
            inner_arrow.start_position(),
            inner_arrow.end_position(),
            ScopeType::FUNCTION_SCOPE,
        );
        assert_true!(
            found_inner.base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"found_inner.has_value()",
            1727
        );
        expect_eq_2!(
            Ptr::to(&mut found_inner.arrow_mut_2().scope_index()),
            Ptr::to(&mut 2),
            i32,
            i32,
            c"found_inner->scope_index()",
            c"2",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            1728
        );
    }
}

pub static DEBUG_SCOPE_INFO_TEST_FIND_CLOSURE_SCOPE_NESTED_ARROW_FUNCTIONS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_debug_scope_info_test_find_closure_scope_nested_arrow_functions_test_test_info() {
    *DEBUG_SCOPE_INFO_TEST_FIND_CLOSURE_SCOPE_NESTED_ARROW_FUNCTIONS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DebugScopeInfoTest".p(), rt::zeroed!(allocator<i8>))).0), c"FindClosureScopeNestedArrowFunctions".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1702)).0), get_type_id_debug_scope_info_test(), SuiteApiResolver::<DebugScopeInfoTest>::get_set_up_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 1702), SuiteApiResolver::<DebugScopeInfoTest>::get_tear_down_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 1702), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDebugScopeInfoTestFindClosureScopeNestedArrowFunctionsTest>(TestFactoryImpl::<DebugScopeInfoTestFindClosureScopeNestedArrowFunctionsTest>::new_debug_scope_info_test_find_closure_scope_nested_arrow_functions_test())).0).release().cast())
    };
}

impl DebugScopeInfoTestFindClosureScopeNestedArrowFunctionsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DebugScopeInfoTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEBUG_SCOPE_INFO_TEST_FIND_CLOSURE_SCOPE_NESTED_ARROW_FUNCTIONS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DebugScopeInfoTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugScopeInfoTestFindClosureScopeNestedArrowFunctionsTestVtable {
    pub destroy: unsafe fn(*mut DebugScopeInfoTestFindClosureScopeNestedArrowFunctionsTest),
    pub delete: unsafe fn(*mut DebugScopeInfoTestFindClosureScopeNestedArrowFunctionsTest),
    pub set_up: unsafe fn(*mut DebugScopeInfoTestFindClosureScopeNestedArrowFunctionsTest),
    pub tear_down: unsafe fn(*mut DebugScopeInfoTestFindClosureScopeNestedArrowFunctionsTest),
    pub test_body: unsafe fn(*mut DebugScopeInfoTestFindClosureScopeNestedArrowFunctionsTest),
    pub setup: unsafe fn(
        *mut DebugScopeInfoTestFindClosureScopeNestedArrowFunctionsTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEBUG_SCOPE_INFO_TEST_FIND_CLOSURE_SCOPE_NESTED_ARROW_FUNCTIONS_TEST_VTABLE: rt::Const<(
    rt::VTable<DebugScopeInfoTestFindClosureScopeNestedArrowFunctionsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DebugScopeInfoTestFindClosureScopeNestedArrowFunctionsTestVtable {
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
pub struct DebugScopeInfoTestFindClosureScopeNoMatchTest {
    pub base: DebugScopeInfoTest,
}

rt::derives!(DebugScopeInfoTestFindClosureScopeNoMatchTest, base: DebugScopeInfoTest);

impl DebugScopeInfoTestFindClosureScopeNoMatchTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        rt::scoped!(ParsedScript, parsed = self.parse_and_serialize(c"function foo() { let a = 1; }".p()));
        let info = <DirectHandle<DebugScriptScopeInfo>>::from_handle(parsed.scope_info);
        rt::object!(
            vector<Ptr<Scope>, allocator<Ptr<Scope>>>,
            ast_scopes = collect_scopes_in_pre_order(parsed.script_scope().cast())
        );
        let foo = *ast_scopes.index_mut(1);
        // Positions that don't belong to any scope.
        expect_false!(find_closure_scope_i32(info, foo.start_position().wrapping_add(1), foo.end_position(), ScopeType::FUNCTION_SCOPE).base.has_value_2(), c"../../test/unittests/debug/debug-scope-info-unittest.cc", c"FindClosureScope(info, foo->start_position() + 1, foo->end_position(), ScopeType::FUNCTION_SCOPE) .has_value()", 1743);
        // Matching positions but the wrong scope type.
        expect_false_2!(
            find_closure_scope_i32(info, foo.start_position(), foo.end_position(), ScopeType::BLOCK_SCOPE)
                .base
                .has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"FindClosureScope(info, foo->start_position(), foo->end_position(), ScopeType::BLOCK_SCOPE) .has_value()",
            1747
        );
    }
}

pub static DEBUG_SCOPE_INFO_TEST_FIND_CLOSURE_SCOPE_NO_MATCH_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_debug_scope_info_test_find_closure_scope_no_match_test_test_info() {
    *DEBUG_SCOPE_INFO_TEST_FIND_CLOSURE_SCOPE_NO_MATCH_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DebugScopeInfoTest".p(), rt::zeroed!(allocator<i8>))).0), c"FindClosureScopeNoMatch".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1731)).0), get_type_id_debug_scope_info_test(), SuiteApiResolver::<DebugScopeInfoTest>::get_set_up_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 1731), SuiteApiResolver::<DebugScopeInfoTest>::get_tear_down_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 1731), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDebugScopeInfoTestFindClosureScopeNoMatchTest>(TestFactoryImpl::<DebugScopeInfoTestFindClosureScopeNoMatchTest>::new_debug_scope_info_test_find_closure_scope_no_match_test())).0).release().cast())
    };
}

impl DebugScopeInfoTestFindClosureScopeNoMatchTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DebugScopeInfoTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEBUG_SCOPE_INFO_TEST_FIND_CLOSURE_SCOPE_NO_MATCH_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DebugScopeInfoTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugScopeInfoTestFindClosureScopeNoMatchTestVtable {
    pub destroy: unsafe fn(*mut DebugScopeInfoTestFindClosureScopeNoMatchTest),
    pub delete: unsafe fn(*mut DebugScopeInfoTestFindClosureScopeNoMatchTest),
    pub set_up: unsafe fn(*mut DebugScopeInfoTestFindClosureScopeNoMatchTest),
    pub tear_down: unsafe fn(*mut DebugScopeInfoTestFindClosureScopeNoMatchTest),
    pub test_body: unsafe fn(*mut DebugScopeInfoTestFindClosureScopeNoMatchTest),
    pub setup: unsafe fn(*mut DebugScopeInfoTestFindClosureScopeNoMatchTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEBUG_SCOPE_INFO_TEST_FIND_CLOSURE_SCOPE_NO_MATCH_TEST_VTABLE: rt::Const<(
    rt::VTable<DebugScopeInfoTestFindClosureScopeNoMatchTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DebugScopeInfoTestFindClosureScopeNoMatchTestVtable {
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
pub struct DebugScopeInfoTestFindClosureScopeMatchesSerializationOrderTest {
    pub base: DebugScopeInfoTest,
}

rt::derives!(DebugScopeInfoTestFindClosureScopeMatchesSerializationOrderTest, base: DebugScopeInfoTest);

impl DebugScopeInfoTestFindClosureScopeMatchesSerializationOrderTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        rt::scoped!(ParsedScript, parsed = self.parse_and_serialize(c"function outer(a = 1) {  let x = 2;  class C { static { let y = 3; } m() { return a; } }  try { } catch (e) { with ({}) { let z = 4; } }  return () => x;}".p()));
        let info = <DirectHandle<DebugScriptScopeInfo>>::from_handle(parsed.scope_info);
        rt::object!(
            vector<Ptr<Scope>, allocator<Ptr<Scope>>>,
            ast_scopes = collect_scopes_in_pre_order(parsed.script_scope().cast())
        );
        assert_eq!(
            Ptr::to(&mut (ast_scopes.size() as i32)),
            Ptr::to(&mut debug_script_scope_count(info.deref())),
            i32,
            i32,
            c"static_cast<int>(ast_scopes.size())",
            c"DebugScriptScopeCount(*info)",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            1763
        );
        let mut i: usize = 0;
        while i < ast_scopes.size() {
            {
                let ast_scope = *ast_scopes.index_mut(i);
                let found = find_closure_scope_i32(
                    info,
                    ast_scope.start_position(),
                    ast_scope.end_position(),
                    ast_scope.scope_type(),
                );
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(found.base.has_value_2()),
                            expected_result: true
                        }
                    );
                    if !gtest_are_.to_bool() {
                        {
                            rt::object!(t = Message::construct());
                            let a = t.shl_i8_array::<24>(Ptr::new(rt::literal(b"no match for AST scope \0"))).shl(i);
                            let a_2 = string_view::of(c"../../test/unittests/debug/debug-scope-info-unittest.cc");
                            rt::object!(
                                string,
                                t_2 = get_bool_assertion_failure_message(
                                    gtest_are_.assertion_result.p(),
                                    c"found.has_value()".p(),
                                    c"false".p(),
                                    c"true".p()
                                )
                            );
                            rt::object!(
                                t_3 = AssertHelper::construct_string_view(
                                    TestPartResultType::FatalFailure,
                                    a_2,
                                    1770,
                                    t_2.to_basic_string_view()
                                )
                            );
                            t_3.assign(a);
                        }
                        return;
                    }
                }
                // Scopes are not unique in (start, end, type), so the lookup returns the
                // first match in serialization order.
                expect_le_4!(
                    Ptr::to(&mut found.arrow_mut_2().scope_index()),
                    Ptr::to(&mut (i as i32)),
                    c"found->scope_index()",
                    c"static_cast<int>(i)",
                    c"../../test/unittests/debug/debug-scope-info-unittest.cc",
                    1773
                );
                expect_eq!(
                    Ptr::to(&mut found.arrow_mut_2().start_position()),
                    Ptr::to(&mut ast_scope.start_position()),
                    i32,
                    i32,
                    c"found->start_position()",
                    c"ast_scope->start_position()",
                    c"../../test/unittests/debug/debug-scope-info-unittest.cc",
                    1774
                );
                expect_eq!(
                    Ptr::to(&mut found.arrow_mut_2().end_position()),
                    Ptr::to(&mut ast_scope.end_position()),
                    i32,
                    i32,
                    c"found->end_position()",
                    c"ast_scope->end_position()",
                    c"../../test/unittests/debug/debug-scope-info-unittest.cc",
                    1775
                );
                expect_eq_2!(
                    Ptr::to(&mut found.arrow_mut_2().scope_type()),
                    Ptr::to(&mut ast_scope.scope_type()),
                    ScopeType,
                    ScopeType,
                    c"found->scope_type()",
                    c"ast_scope->scope_type()",
                    c"../../test/unittests/debug/debug-scope-info-unittest.cc",
                    1776
                );
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static DEBUG_SCOPE_INFO_TEST_FIND_CLOSURE_SCOPE_MATCHES_SERIALIZATION_ORDER_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_debug_scope_info_test_find_closure_scope_matches_serialization_order_test_test_info() {
    *DEBUG_SCOPE_INFO_TEST_FIND_CLOSURE_SCOPE_MATCHES_SERIALIZATION_ORDER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DebugScopeInfoTest".p(), rt::zeroed!(allocator<i8>))).0), c"FindClosureScopeMatchesSerializationOrder".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1750)).0), get_type_id_debug_scope_info_test(), SuiteApiResolver::<DebugScopeInfoTest>::get_set_up_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 1750), SuiteApiResolver::<DebugScopeInfoTest>::get_tear_down_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 1750), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDebugScopeInfoTestFindClosureScopeMatchesSerializationOrderTest>(TestFactoryImpl::<DebugScopeInfoTestFindClosureScopeMatchesSerializationOrderTest>::new_debug_scope_info_test_find_closure_scope_matches_serialization_order_test())).0).release().cast())
    };
}

impl DebugScopeInfoTestFindClosureScopeMatchesSerializationOrderTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DebugScopeInfoTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEBUG_SCOPE_INFO_TEST_FIND_CLOSURE_SCOPE_MATCHES_SERIALIZATION_ORDER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DebugScopeInfoTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugScopeInfoTestFindClosureScopeMatchesSerializationOrderTestVtable {
    pub destroy: unsafe fn(*mut DebugScopeInfoTestFindClosureScopeMatchesSerializationOrderTest),
    pub delete: unsafe fn(*mut DebugScopeInfoTestFindClosureScopeMatchesSerializationOrderTest),
    pub set_up: unsafe fn(*mut DebugScopeInfoTestFindClosureScopeMatchesSerializationOrderTest),
    pub tear_down: unsafe fn(*mut DebugScopeInfoTestFindClosureScopeMatchesSerializationOrderTest),
    pub test_body: unsafe fn(*mut DebugScopeInfoTestFindClosureScopeMatchesSerializationOrderTest),
    pub setup: unsafe fn(
        *mut DebugScopeInfoTestFindClosureScopeMatchesSerializationOrderTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEBUG_SCOPE_INFO_TEST_FIND_CLOSURE_SCOPE_MATCHES_SERIALIZATION_ORDER_TEST_VTABLE: rt::Const<(
    rt::VTable<DebugScopeInfoTestFindClosureScopeMatchesSerializationOrderTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DebugScopeInfoTestFindClosureScopeMatchesSerializationOrderTestVtable {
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
pub struct DebugScopeInfoTestFindClosureScopeForModuleScopeTest {
    pub base: DebugScopeInfoTest,
}

rt::derives!(DebugScopeInfoTestFindClosureScopeForModuleScopeTest, base: DebugScopeInfoTest);

impl DebugScopeInfoTestFindClosureScopeForModuleScopeTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(v8_local_handle::HandleScope::new(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        // is_module
        rt::local!(
            origin = ScriptOrigin::construct(
                Local::from_local(TestWithIsolate::new_string(self, c"module.js".p())),
                0,
                0,
                false,
                -1,
                Local::new(),
                false,
                false,
                true,
                Local::new()
            )
        );
        rt::scoped!(
            ScriptCompilerSource,
            script_source = ScriptCompilerSource::with_origin(
                TestWithIsolate::new_string(
                    self,
                    c"let module_x = 42;\nexport function getX() { return module_x; }".p()
                ),
                origin,
                Ptr::null(),
                Ptr::null()
            )
        );
        let module = Ptr::to(&mut ScriptCompiler::compile_module(
            WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            script_source.p(),
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
        ))
        .to_local_checked();
        let sfi = <DirectHandle<SharedFunctionInfo>>::from_handle(Utils::open_handle_unbound_module_script(
            module.get_unbound_module_script().deref(),
        ));
        let script = <DirectHandle<Script>>::with_object(
            cast::<Script, HeapObject, _, Tagged<Script>>(sfi.script()),
            self.isolate(),
        );
        self.isolate().debug().clear_script_scope_infos();
        let info = ensure_debug_script_scope_info(self.isolate(), script);
        assert_false!(
            info.base.is_null(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"info.is_null()",
            1799
        );
        let root = DebugScriptScope::from_index(DirectHandle::from_handle(info), 0);
        assert_true!(
            root.is_module_scope(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"root.is_module_scope()",
            1802
        );
        let found = find_closure_scope_i32(
            DirectHandle::from_handle(info),
            root.start_position(),
            root.end_position(),
            ScopeType::MODULE_SCOPE,
        );
        assert_true!(
            found.base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"found.has_value()",
            1807
        );
        expect_eq_2!(
            Ptr::to(&mut found.arrow_mut_2().scope_index()),
            Ptr::to(&mut 0),
            i32,
            i32,
            c"found->scope_index()",
            c"0",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            1808
        );
    }
}

pub static DEBUG_SCOPE_INFO_TEST_FIND_CLOSURE_SCOPE_FOR_MODULE_SCOPE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_debug_scope_info_test_find_closure_scope_for_module_scope_test_test_info() {
    *DEBUG_SCOPE_INFO_TEST_FIND_CLOSURE_SCOPE_FOR_MODULE_SCOPE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DebugScopeInfoTest".p(), rt::zeroed!(allocator<i8>))).0), c"FindClosureScopeForModuleScope".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1780)).0), get_type_id_debug_scope_info_test(), SuiteApiResolver::<DebugScopeInfoTest>::get_set_up_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 1780), SuiteApiResolver::<DebugScopeInfoTest>::get_tear_down_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 1780), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDebugScopeInfoTestFindClosureScopeForModuleScopeTest>(TestFactoryImpl::<DebugScopeInfoTestFindClosureScopeForModuleScopeTest>::new_debug_scope_info_test_find_closure_scope_for_module_scope_test())).0).release().cast())
    };
}

impl DebugScopeInfoTestFindClosureScopeForModuleScopeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DebugScopeInfoTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEBUG_SCOPE_INFO_TEST_FIND_CLOSURE_SCOPE_FOR_MODULE_SCOPE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DebugScopeInfoTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugScopeInfoTestFindClosureScopeForModuleScopeTestVtable {
    pub destroy: unsafe fn(*mut DebugScopeInfoTestFindClosureScopeForModuleScopeTest),
    pub delete: unsafe fn(*mut DebugScopeInfoTestFindClosureScopeForModuleScopeTest),
    pub set_up: unsafe fn(*mut DebugScopeInfoTestFindClosureScopeForModuleScopeTest),
    pub tear_down: unsafe fn(*mut DebugScopeInfoTestFindClosureScopeForModuleScopeTest),
    pub test_body: unsafe fn(*mut DebugScopeInfoTestFindClosureScopeForModuleScopeTest),
    pub setup:
        unsafe fn(*mut DebugScopeInfoTestFindClosureScopeForModuleScopeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEBUG_SCOPE_INFO_TEST_FIND_CLOSURE_SCOPE_FOR_MODULE_SCOPE_TEST_VTABLE: rt::Const<(
    rt::VTable<DebugScopeInfoTestFindClosureScopeForModuleScopeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DebugScopeInfoTestFindClosureScopeForModuleScopeTestVtable {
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
pub struct DebugScopeInfoTestFindInnermostScopeNestedBlocksTest {
    pub base: DebugScopeInfoTest,
}

rt::derives!(DebugScopeInfoTestFindInnermostScopeNestedBlocksTest, base: DebugScopeInfoTest);

impl DebugScopeInfoTestFindInnermostScopeNestedBlocksTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        let source = c"function foo() { let a = 1; { let b = 2; { let c = 3; } } }".p();
        rt::scoped!(ParsedScript, parsed = self.parse_and_serialize(source));
        let info = <DirectHandle<DebugScriptScopeInfo>>::from_handle(parsed.scope_info);
        let foo = DebugScriptScope::from_index(info, 1);
        assert_true!(
            foo.is_function_scope(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"foo.is_function_scope()",
            1819
        );
        let outer_block = find_innermost_scope(foo, position_of(source, c"let b".p()).wrapping_add(1));
        expect_eq!(
            Ptr::to(&mut outer_block.scope_index()),
            Ptr::to(&mut 2),
            i32,
            i32,
            c"outer_block.scope_index()",
            c"2",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            1823
        );
        expect_true!(
            outer_block.is_block_scope(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"outer_block.is_block_scope()",
            1824
        );
        let inner_block = find_innermost_scope(foo, position_of(source, c"let c".p()).wrapping_add(1));
        expect_eq!(
            Ptr::to(&mut inner_block.scope_index()),
            Ptr::to(&mut 3),
            i32,
            i32,
            c"inner_block.scope_index()",
            c"3",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            1828
        );
        expect_true!(
            inner_block.is_block_scope(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"inner_block.is_block_scope()",
            1829
        );
        // Positions outside of any block resolve to the closure scope itself.
        let function_scope = find_innermost_scope(foo, position_of(source, c"let a".p()).wrapping_add(1));
        expect_eq_2!(
            Ptr::to(&mut function_scope.scope_index()),
            Ptr::to(&mut foo.scope_index()),
            i32,
            i32,
            c"function_scope.scope_index()",
            c"foo.scope_index()",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            1834
        );
    }
}

pub static DEBUG_SCOPE_INFO_TEST_FIND_INNERMOST_SCOPE_NESTED_BLOCKS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_debug_scope_info_test_find_innermost_scope_nested_blocks_test_test_info() {
    *DEBUG_SCOPE_INFO_TEST_FIND_INNERMOST_SCOPE_NESTED_BLOCKS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DebugScopeInfoTest".p(), rt::zeroed!(allocator<i8>))).0), c"FindInnermostScopeNestedBlocks".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1811)).0), get_type_id_debug_scope_info_test(), SuiteApiResolver::<DebugScopeInfoTest>::get_set_up_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 1811), SuiteApiResolver::<DebugScopeInfoTest>::get_tear_down_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 1811), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDebugScopeInfoTestFindInnermostScopeNestedBlocksTest>(TestFactoryImpl::<DebugScopeInfoTestFindInnermostScopeNestedBlocksTest>::new_debug_scope_info_test_find_innermost_scope_nested_blocks_test())).0).release().cast())
    };
}

impl DebugScopeInfoTestFindInnermostScopeNestedBlocksTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DebugScopeInfoTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEBUG_SCOPE_INFO_TEST_FIND_INNERMOST_SCOPE_NESTED_BLOCKS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DebugScopeInfoTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugScopeInfoTestFindInnermostScopeNestedBlocksTestVtable {
    pub destroy: unsafe fn(*mut DebugScopeInfoTestFindInnermostScopeNestedBlocksTest),
    pub delete: unsafe fn(*mut DebugScopeInfoTestFindInnermostScopeNestedBlocksTest),
    pub set_up: unsafe fn(*mut DebugScopeInfoTestFindInnermostScopeNestedBlocksTest),
    pub tear_down: unsafe fn(*mut DebugScopeInfoTestFindInnermostScopeNestedBlocksTest),
    pub test_body: unsafe fn(*mut DebugScopeInfoTestFindInnermostScopeNestedBlocksTest),
    pub setup:
        unsafe fn(*mut DebugScopeInfoTestFindInnermostScopeNestedBlocksTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEBUG_SCOPE_INFO_TEST_FIND_INNERMOST_SCOPE_NESTED_BLOCKS_TEST_VTABLE: rt::Const<(
    rt::VTable<DebugScopeInfoTestFindInnermostScopeNestedBlocksTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DebugScopeInfoTestFindInnermostScopeNestedBlocksTestVtable {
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
pub struct DebugScopeInfoTestFindInnermostScopeStartsAtClosureScopeTest {
    pub base: DebugScopeInfoTest,
}

rt::derives!(DebugScopeInfoTestFindInnermostScopeStartsAtClosureScopeTest, base: DebugScopeInfoTest);

impl DebugScopeInfoTestFindInnermostScopeStartsAtClosureScopeTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        // The block scope of `bar` is not a descendant of `foo`, so searching from
        // `foo` for a position inside `bar` must not leave `foo`.
        let source = c"function foo() { let a = 1; } function bar() { { let b = 2; } }".p();
        rt::scoped!(ParsedScript, parsed = self.parse_and_serialize(source));
        let info = <DirectHandle<DebugScriptScopeInfo>>::from_handle(parsed.scope_info);
        let foo = DebugScriptScope::from_index(info, 3);
        assert_true!(
            foo.is_function_scope(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"foo.is_function_scope()",
            1847
        );
        assert_eq!(
            Ptr::to(&mut foo.start_position()),
            Ptr::to(&mut position_of(source, c"() {".p())),
            i32,
            i32,
            c"foo.start_position()",
            c"PositionOf(source, \"() {\")",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            1848
        );
        let found = find_innermost_scope(foo, position_of(source, c"let b".p()).wrapping_add(1));
        expect_eq_2!(
            Ptr::to(&mut found.scope_index()),
            Ptr::to(&mut foo.scope_index()),
            i32,
            i32,
            c"found.scope_index()",
            c"foo.scope_index()",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            1852
        );
    }
}

pub static DEBUG_SCOPE_INFO_TEST_FIND_INNERMOST_SCOPE_STARTS_AT_CLOSURE_SCOPE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_debug_scope_info_test_find_innermost_scope_starts_at_closure_scope_test_test_info() {
    *DEBUG_SCOPE_INFO_TEST_FIND_INNERMOST_SCOPE_STARTS_AT_CLOSURE_SCOPE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DebugScopeInfoTest".p(), rt::zeroed!(allocator<i8>))).0), c"FindInnermostScopeStartsAtClosureScope".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1837)).0), get_type_id_debug_scope_info_test(), SuiteApiResolver::<DebugScopeInfoTest>::get_set_up_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 1837), SuiteApiResolver::<DebugScopeInfoTest>::get_tear_down_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 1837), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDebugScopeInfoTestFindInnermostScopeStartsAtClosureScopeTest>(TestFactoryImpl::<DebugScopeInfoTestFindInnermostScopeStartsAtClosureScopeTest>::new_debug_scope_info_test_find_innermost_scope_starts_at_closure_scope_test())).0).release().cast())
    };
}

impl DebugScopeInfoTestFindInnermostScopeStartsAtClosureScopeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DebugScopeInfoTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEBUG_SCOPE_INFO_TEST_FIND_INNERMOST_SCOPE_STARTS_AT_CLOSURE_SCOPE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DebugScopeInfoTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugScopeInfoTestFindInnermostScopeStartsAtClosureScopeTestVtable {
    pub destroy: unsafe fn(*mut DebugScopeInfoTestFindInnermostScopeStartsAtClosureScopeTest),
    pub delete: unsafe fn(*mut DebugScopeInfoTestFindInnermostScopeStartsAtClosureScopeTest),
    pub set_up: unsafe fn(*mut DebugScopeInfoTestFindInnermostScopeStartsAtClosureScopeTest),
    pub tear_down: unsafe fn(*mut DebugScopeInfoTestFindInnermostScopeStartsAtClosureScopeTest),
    pub test_body: unsafe fn(*mut DebugScopeInfoTestFindInnermostScopeStartsAtClosureScopeTest),
    pub setup: unsafe fn(
        *mut DebugScopeInfoTestFindInnermostScopeStartsAtClosureScopeTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEBUG_SCOPE_INFO_TEST_FIND_INNERMOST_SCOPE_STARTS_AT_CLOSURE_SCOPE_TEST_VTABLE: rt::Const<(
    rt::VTable<DebugScopeInfoTestFindInnermostScopeStartsAtClosureScopeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DebugScopeInfoTestFindInnermostScopeStartsAtClosureScopeTestVtable {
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
pub struct DebugScopeInfoTestFindInnermostScopeCatchScopeTest {
    pub base: DebugScopeInfoTest,
}

rt::derives!(DebugScopeInfoTestFindInnermostScopeCatchScopeTest, base: DebugScopeInfoTest);

impl DebugScopeInfoTestFindInnermostScopeCatchScopeTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        let source = c"function foo() { try { } catch (e) { let a = 1; } }".p();
        rt::scoped!(ParsedScript, parsed = self.parse_and_serialize(source));
        let info = <DirectHandle<DebugScriptScopeInfo>>::from_handle(parsed.scope_info);
        let foo = DebugScriptScope::from_index(info, 1);
        assert_true!(
            foo.is_function_scope(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"foo.is_function_scope()",
            1862
        );
        let found = find_innermost_scope(foo, position_of(source, c"let a".p()).wrapping_add(1));
        // The catch scope holds `e` and has the catch body block scope as its child.
        expect_true!(
            found.is_block_scope() || found.is_catch_scope(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"found.is_block_scope() || found.is_catch_scope()",
            1867
        );
        let catch_scope = find_first_scope_of_type(info, ScopeType::CATCH_SCOPE);
        assert_true!(
            catch_scope.base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"catch_scope.has_value()",
            1870
        );
        expect_ge_2!(
            Ptr::to(&mut found.start_position()),
            Ptr::to(&mut catch_scope.arrow_mut_2().start_position()),
            c"found.start_position()",
            c"catch_scope->start_position()",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            1871
        );
        expect_le_3!(
            Ptr::to(&mut found.end_position()),
            Ptr::to(&mut catch_scope.arrow_mut_2().end_position()),
            c"found.end_position()",
            c"catch_scope->end_position()",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            1872
        );
    }
}

pub static DEBUG_SCOPE_INFO_TEST_FIND_INNERMOST_SCOPE_CATCH_SCOPE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_debug_scope_info_test_find_innermost_scope_catch_scope_test_test_info() {
    *DEBUG_SCOPE_INFO_TEST_FIND_INNERMOST_SCOPE_CATCH_SCOPE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DebugScopeInfoTest".p(), rt::zeroed!(allocator<i8>))).0), c"FindInnermostScopeCatchScope".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1855)).0), get_type_id_debug_scope_info_test(), SuiteApiResolver::<DebugScopeInfoTest>::get_set_up_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 1855), SuiteApiResolver::<DebugScopeInfoTest>::get_tear_down_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 1855), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDebugScopeInfoTestFindInnermostScopeCatchScopeTest>(TestFactoryImpl::<DebugScopeInfoTestFindInnermostScopeCatchScopeTest>::new_debug_scope_info_test_find_innermost_scope_catch_scope_test())).0).release().cast())
    };
}

impl DebugScopeInfoTestFindInnermostScopeCatchScopeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DebugScopeInfoTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEBUG_SCOPE_INFO_TEST_FIND_INNERMOST_SCOPE_CATCH_SCOPE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DebugScopeInfoTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugScopeInfoTestFindInnermostScopeCatchScopeTestVtable {
    pub destroy: unsafe fn(*mut DebugScopeInfoTestFindInnermostScopeCatchScopeTest),
    pub delete: unsafe fn(*mut DebugScopeInfoTestFindInnermostScopeCatchScopeTest),
    pub set_up: unsafe fn(*mut DebugScopeInfoTestFindInnermostScopeCatchScopeTest),
    pub tear_down: unsafe fn(*mut DebugScopeInfoTestFindInnermostScopeCatchScopeTest),
    pub test_body: unsafe fn(*mut DebugScopeInfoTestFindInnermostScopeCatchScopeTest),
    pub setup: unsafe fn(*mut DebugScopeInfoTestFindInnermostScopeCatchScopeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEBUG_SCOPE_INFO_TEST_FIND_INNERMOST_SCOPE_CATCH_SCOPE_TEST_VTABLE: rt::Const<(
    rt::VTable<DebugScopeInfoTestFindInnermostScopeCatchScopeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DebugScopeInfoTestFindInnermostScopeCatchScopeTestVtable {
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
pub struct DebugScopeInfoTestFindInnermostScopeWithScopeTest {
    pub base: DebugScopeInfoTest,
}

rt::derives!(DebugScopeInfoTestFindInnermostScopeWithScopeTest, base: DebugScopeInfoTest);

impl DebugScopeInfoTestFindInnermostScopeWithScopeTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        let source = c"function foo() { with ({}) { let a = 1; } }".p();
        rt::scoped!(ParsedScript, parsed = self.parse_and_serialize(source));
        let info = <DirectHandle<DebugScriptScopeInfo>>::from_handle(parsed.scope_info);
        let foo = DebugScriptScope::from_index(info, 1);
        let with_scope = find_first_scope_of_type(info, ScopeType::WITH_SCOPE);
        assert_true!(
            with_scope.base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"with_scope.has_value()",
            1884
        );
        // "with" scopes accept their start position, because the context can already
        // be pushed while the source position still points at the header.
        let found = find_innermost_scope(foo, with_scope.arrow_mut_2().start_position());
        expect_eq_2!(
            Ptr::to(&mut found.scope_index()),
            Ptr::to(&mut with_scope.arrow_mut_2().scope_index()),
            i32,
            i32,
            c"found.scope_index()",
            c"with_scope->scope_index()",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            1890
        );
    }
}

pub static DEBUG_SCOPE_INFO_TEST_FIND_INNERMOST_SCOPE_WITH_SCOPE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_debug_scope_info_test_find_innermost_scope_with_scope_test_test_info() {
    *DEBUG_SCOPE_INFO_TEST_FIND_INNERMOST_SCOPE_WITH_SCOPE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DebugScopeInfoTest".p(), rt::zeroed!(allocator<i8>))).0), c"FindInnermostScopeWithScope".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1875)).0), get_type_id_debug_scope_info_test(), SuiteApiResolver::<DebugScopeInfoTest>::get_set_up_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 1875), SuiteApiResolver::<DebugScopeInfoTest>::get_tear_down_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 1875), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDebugScopeInfoTestFindInnermostScopeWithScopeTest>(TestFactoryImpl::<DebugScopeInfoTestFindInnermostScopeWithScopeTest>::new_debug_scope_info_test_find_innermost_scope_with_scope_test())).0).release().cast())
    };
}

impl DebugScopeInfoTestFindInnermostScopeWithScopeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DebugScopeInfoTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEBUG_SCOPE_INFO_TEST_FIND_INNERMOST_SCOPE_WITH_SCOPE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DebugScopeInfoTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugScopeInfoTestFindInnermostScopeWithScopeTestVtable {
    pub destroy: unsafe fn(*mut DebugScopeInfoTestFindInnermostScopeWithScopeTest),
    pub delete: unsafe fn(*mut DebugScopeInfoTestFindInnermostScopeWithScopeTest),
    pub set_up: unsafe fn(*mut DebugScopeInfoTestFindInnermostScopeWithScopeTest),
    pub tear_down: unsafe fn(*mut DebugScopeInfoTestFindInnermostScopeWithScopeTest),
    pub test_body: unsafe fn(*mut DebugScopeInfoTestFindInnermostScopeWithScopeTest),
    pub setup: unsafe fn(*mut DebugScopeInfoTestFindInnermostScopeWithScopeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEBUG_SCOPE_INFO_TEST_FIND_INNERMOST_SCOPE_WITH_SCOPE_TEST_VTABLE: rt::Const<(
    rt::VTable<DebugScopeInfoTestFindInnermostScopeWithScopeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DebugScopeInfoTestFindInnermostScopeWithScopeTestVtable {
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
pub struct DebugScopeInfoTestFindInnermostScopeClassScopeTest {
    pub base: DebugScopeInfoTest,
}

rt::derives!(DebugScopeInfoTestFindInnermostScopeClassScopeTest, base: DebugScopeInfoTest);

impl DebugScopeInfoTestFindInnermostScopeClassScopeTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        let source = c"function foo() { class C { m() {} } }".p();
        rt::scoped!(ParsedScript, parsed = self.parse_and_serialize(source));
        let info = <DirectHandle<DebugScriptScopeInfo>>::from_handle(parsed.scope_info);
        let foo = DebugScriptScope::from_index(info, 1);
        let class_scope = find_first_scope_of_type(info, ScopeType::CLASS_SCOPE);
        assert_true!(
            class_scope.base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"class_scope.has_value()",
            1902
        );
        // Class scopes accept their start position, because the class context is
        // already pushed while the source position still points at Token::Class.
        let found = find_innermost_scope(foo, class_scope.arrow_mut_2().start_position());
        expect_eq_2!(
            Ptr::to(&mut found.scope_index()),
            Ptr::to(&mut class_scope.arrow_mut_2().scope_index()),
            i32,
            i32,
            c"found.scope_index()",
            c"class_scope->scope_index()",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            1908
        );
    }
}

pub static DEBUG_SCOPE_INFO_TEST_FIND_INNERMOST_SCOPE_CLASS_SCOPE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_debug_scope_info_test_find_innermost_scope_class_scope_test_test_info() {
    *DEBUG_SCOPE_INFO_TEST_FIND_INNERMOST_SCOPE_CLASS_SCOPE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DebugScopeInfoTest".p(), rt::zeroed!(allocator<i8>))).0), c"FindInnermostScopeClassScope".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1893)).0), get_type_id_debug_scope_info_test(), SuiteApiResolver::<DebugScopeInfoTest>::get_set_up_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 1893), SuiteApiResolver::<DebugScopeInfoTest>::get_tear_down_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 1893), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDebugScopeInfoTestFindInnermostScopeClassScopeTest>(TestFactoryImpl::<DebugScopeInfoTestFindInnermostScopeClassScopeTest>::new_debug_scope_info_test_find_innermost_scope_class_scope_test())).0).release().cast())
    };
}

impl DebugScopeInfoTestFindInnermostScopeClassScopeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DebugScopeInfoTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEBUG_SCOPE_INFO_TEST_FIND_INNERMOST_SCOPE_CLASS_SCOPE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DebugScopeInfoTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugScopeInfoTestFindInnermostScopeClassScopeTestVtable {
    pub destroy: unsafe fn(*mut DebugScopeInfoTestFindInnermostScopeClassScopeTest),
    pub delete: unsafe fn(*mut DebugScopeInfoTestFindInnermostScopeClassScopeTest),
    pub set_up: unsafe fn(*mut DebugScopeInfoTestFindInnermostScopeClassScopeTest),
    pub tear_down: unsafe fn(*mut DebugScopeInfoTestFindInnermostScopeClassScopeTest),
    pub test_body: unsafe fn(*mut DebugScopeInfoTestFindInnermostScopeClassScopeTest),
    pub setup: unsafe fn(*mut DebugScopeInfoTestFindInnermostScopeClassScopeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEBUG_SCOPE_INFO_TEST_FIND_INNERMOST_SCOPE_CLASS_SCOPE_TEST_VTABLE: rt::Const<(
    rt::VTable<DebugScopeInfoTestFindInnermostScopeClassScopeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DebugScopeInfoTestFindInnermostScopeClassScopeTestVtable {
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
pub struct DebugScopeInfoTestFindInnermostScopeSkipsFunctionScopesTest {
    pub base: DebugScopeInfoTest,
}

rt::derives!(DebugScopeInfoTestFindInnermostScopeSkipsFunctionScopesTest, base: DebugScopeInfoTest);

impl DebugScopeInfoTestFindInnermostScopeSkipsFunctionScopesTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        let source = c"const f = a => b => { let c = a + b; return c; };".p();
        rt::scoped!(ParsedScript, parsed = self.parse_and_serialize(source));
        let info = <DirectHandle<DebugScriptScopeInfo>>::from_handle(parsed.scope_info);
        let script_scope = DebugScriptScope::from_index(info, 0);
        let outer_arrow = DebugScriptScope::from_index(info, 1);
        let inner_arrow = DebugScriptScope::from_index(info, 2);
        assert_true!(
            outer_arrow.is_function_scope(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"outer_arrow.is_function_scope()",
            1920
        );
        assert_true!(
            inner_arrow.is_function_scope(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"inner_arrow.is_function_scope()",
            1921
        );
        let body_pos = position_of(source, c"let c".p()).wrapping_add(1);
        // Searching from `script_scope` or `outer_arrow` must not descend into child
        // FUNCTION_SCOPEs.
        expect_eq!(
            Ptr::to(&mut find_innermost_scope(script_scope, body_pos).scope_index()),
            Ptr::to(&mut script_scope.scope_index()),
            i32,
            i32,
            c"FindInnermostScope(script_scope, body_pos).scope_index()",
            c"script_scope.scope_index()",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            1927
        );
        expect_eq!(
            Ptr::to(&mut find_innermost_scope(outer_arrow, body_pos).scope_index()),
            Ptr::to(&mut outer_arrow.scope_index()),
            i32,
            i32,
            c"FindInnermostScope(outer_arrow, body_pos).scope_index()",
            c"outer_arrow.scope_index()",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            1929
        );
        expect_eq_2!(
            Ptr::to(&mut find_innermost_scope(inner_arrow, body_pos).scope_index()),
            Ptr::to(&mut inner_arrow.scope_index()),
            i32,
            i32,
            c"FindInnermostScope(inner_arrow, body_pos).scope_index()",
            c"inner_arrow.scope_index()",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            1931
        );
    }
}

pub static DEBUG_SCOPE_INFO_TEST_FIND_INNERMOST_SCOPE_SKIPS_FUNCTION_SCOPES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_debug_scope_info_test_find_innermost_scope_skips_function_scopes_test_test_info() {
    *DEBUG_SCOPE_INFO_TEST_FIND_INNERMOST_SCOPE_SKIPS_FUNCTION_SCOPES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DebugScopeInfoTest".p(), rt::zeroed!(allocator<i8>))).0), c"FindInnermostScopeSkipsFunctionScopes".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1911)).0), get_type_id_debug_scope_info_test(), SuiteApiResolver::<DebugScopeInfoTest>::get_set_up_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 1911), SuiteApiResolver::<DebugScopeInfoTest>::get_tear_down_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 1911), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDebugScopeInfoTestFindInnermostScopeSkipsFunctionScopesTest>(TestFactoryImpl::<DebugScopeInfoTestFindInnermostScopeSkipsFunctionScopesTest>::new_debug_scope_info_test_find_innermost_scope_skips_function_scopes_test())).0).release().cast())
    };
}

impl DebugScopeInfoTestFindInnermostScopeSkipsFunctionScopesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DebugScopeInfoTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEBUG_SCOPE_INFO_TEST_FIND_INNERMOST_SCOPE_SKIPS_FUNCTION_SCOPES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DebugScopeInfoTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugScopeInfoTestFindInnermostScopeSkipsFunctionScopesTestVtable {
    pub destroy: unsafe fn(*mut DebugScopeInfoTestFindInnermostScopeSkipsFunctionScopesTest),
    pub delete: unsafe fn(*mut DebugScopeInfoTestFindInnermostScopeSkipsFunctionScopesTest),
    pub set_up: unsafe fn(*mut DebugScopeInfoTestFindInnermostScopeSkipsFunctionScopesTest),
    pub tear_down: unsafe fn(*mut DebugScopeInfoTestFindInnermostScopeSkipsFunctionScopesTest),
    pub test_body: unsafe fn(*mut DebugScopeInfoTestFindInnermostScopeSkipsFunctionScopesTest),
    pub setup: unsafe fn(
        *mut DebugScopeInfoTestFindInnermostScopeSkipsFunctionScopesTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEBUG_SCOPE_INFO_TEST_FIND_INNERMOST_SCOPE_SKIPS_FUNCTION_SCOPES_TEST_VTABLE: rt::Const<(
    rt::VTable<DebugScopeInfoTestFindInnermostScopeSkipsFunctionScopesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DebugScopeInfoTestFindInnermostScopeSkipsFunctionScopesTestVtable {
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
pub struct DebugScopeInfoTestFindInnermostScopeClassComputedFieldKeyTest {
    pub base: DebugScopeInfoTest,
}

rt::derives!(DebugScopeInfoTestFindInnermostScopeClassComputedFieldKeyTest, base: DebugScopeInfoTest);

impl DebugScopeInfoTestFindInnermostScopeClassComputedFieldKeyTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        // The synthetic instance_members_initializer_function FUNCTION_SCOPE spans
        // from `a = 1` to `b = 3`, straddling `[computed()]`. Searching from `foo`
        // for a position inside `computed()` must stop at `CLASS_SCOPE` and not
        // descend into the synthetic initializer FUNCTION_SCOPE.
        let source = c"function foo() { class C { a = 1; [computed()] = 2; b = 3; } }".p();
        rt::scoped!(ParsedScript, parsed = self.parse_and_serialize(source));
        let info = <DirectHandle<DebugScriptScopeInfo>>::from_handle(parsed.scope_info);
        let foo = DebugScriptScope::from_index(info, 1);
        assert_true!(
            foo.is_function_scope(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"foo.is_function_scope()",
            1946
        );
        let class_scope = find_first_scope_of_type(info, ScopeType::CLASS_SCOPE);
        assert_true!(
            class_scope.base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"class_scope.has_value()",
            1949
        );
        let found = find_innermost_scope(foo, position_of(source, c"computed()".p()));
        expect_eq_2!(
            Ptr::to(&mut found.scope_index()),
            Ptr::to(&mut class_scope.arrow_mut_2().scope_index()),
            i32,
            i32,
            c"found.scope_index()",
            c"class_scope->scope_index()",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            1953
        );
    }
}

pub static DEBUG_SCOPE_INFO_TEST_FIND_INNERMOST_SCOPE_CLASS_COMPUTED_FIELD_KEY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_debug_scope_info_test_find_innermost_scope_class_computed_field_key_test_test_info() {
    *DEBUG_SCOPE_INFO_TEST_FIND_INNERMOST_SCOPE_CLASS_COMPUTED_FIELD_KEY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DebugScopeInfoTest".p(), rt::zeroed!(allocator<i8>))).0), c"FindInnermostScopeClassComputedFieldKey".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1934)).0), get_type_id_debug_scope_info_test(), SuiteApiResolver::<DebugScopeInfoTest>::get_set_up_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 1934), SuiteApiResolver::<DebugScopeInfoTest>::get_tear_down_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 1934), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDebugScopeInfoTestFindInnermostScopeClassComputedFieldKeyTest>(TestFactoryImpl::<DebugScopeInfoTestFindInnermostScopeClassComputedFieldKeyTest>::new_debug_scope_info_test_find_innermost_scope_class_computed_field_key_test())).0).release().cast())
    };
}

impl DebugScopeInfoTestFindInnermostScopeClassComputedFieldKeyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DebugScopeInfoTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEBUG_SCOPE_INFO_TEST_FIND_INNERMOST_SCOPE_CLASS_COMPUTED_FIELD_KEY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DebugScopeInfoTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugScopeInfoTestFindInnermostScopeClassComputedFieldKeyTestVtable {
    pub destroy: unsafe fn(*mut DebugScopeInfoTestFindInnermostScopeClassComputedFieldKeyTest),
    pub delete: unsafe fn(*mut DebugScopeInfoTestFindInnermostScopeClassComputedFieldKeyTest),
    pub set_up: unsafe fn(*mut DebugScopeInfoTestFindInnermostScopeClassComputedFieldKeyTest),
    pub tear_down: unsafe fn(*mut DebugScopeInfoTestFindInnermostScopeClassComputedFieldKeyTest),
    pub test_body: unsafe fn(*mut DebugScopeInfoTestFindInnermostScopeClassComputedFieldKeyTest),
    pub setup: unsafe fn(
        *mut DebugScopeInfoTestFindInnermostScopeClassComputedFieldKeyTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEBUG_SCOPE_INFO_TEST_FIND_INNERMOST_SCOPE_CLASS_COMPUTED_FIELD_KEY_TEST_VTABLE: rt::Const<(
    rt::VTable<DebugScopeInfoTestFindInnermostScopeClassComputedFieldKeyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DebugScopeInfoTestFindInnermostScopeClassComputedFieldKeyTestVtable {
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
pub struct DebugScopeInfoTestFindInnermostScopeOutsideOfClosureScopeTest {
    pub base: DebugScopeInfoTest,
}

rt::derives!(DebugScopeInfoTestFindInnermostScopeOutsideOfClosureScopeTest, base: DebugScopeInfoTest);

impl DebugScopeInfoTestFindInnermostScopeOutsideOfClosureScopeTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        let source = c"function foo() { let a = 1; } let b = 2;".p();
        rt::scoped!(ParsedScript, parsed = self.parse_and_serialize(source));
        let info = <DirectHandle<DebugScriptScopeInfo>>::from_handle(parsed.scope_info);
        let foo = DebugScriptScope::from_index(info, 1);
        // A position that isn't covered by `foo` at all still returns `foo`, there
        // is nothing tighter to descend into.
        let found = find_innermost_scope(foo, position_of(source, c"let b".p()).wrapping_add(1));
        expect_eq_2!(
            Ptr::to(&mut found.scope_index()),
            Ptr::to(&mut foo.scope_index()),
            i32,
            i32,
            c"found.scope_index()",
            c"foo.scope_index()",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            1967
        );
    }
}

pub static DEBUG_SCOPE_INFO_TEST_FIND_INNERMOST_SCOPE_OUTSIDE_OF_CLOSURE_SCOPE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_debug_scope_info_test_find_innermost_scope_outside_of_closure_scope_test_test_info() {
    *DEBUG_SCOPE_INFO_TEST_FIND_INNERMOST_SCOPE_OUTSIDE_OF_CLOSURE_SCOPE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DebugScopeInfoTest".p(), rt::zeroed!(allocator<i8>))).0), c"FindInnermostScopeOutsideOfClosureScope".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1956)).0), get_type_id_debug_scope_info_test(), SuiteApiResolver::<DebugScopeInfoTest>::get_set_up_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 1956), SuiteApiResolver::<DebugScopeInfoTest>::get_tear_down_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 1956), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDebugScopeInfoTestFindInnermostScopeOutsideOfClosureScopeTest>(TestFactoryImpl::<DebugScopeInfoTestFindInnermostScopeOutsideOfClosureScopeTest>::new_debug_scope_info_test_find_innermost_scope_outside_of_closure_scope_test())).0).release().cast())
    };
}

impl DebugScopeInfoTestFindInnermostScopeOutsideOfClosureScopeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DebugScopeInfoTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEBUG_SCOPE_INFO_TEST_FIND_INNERMOST_SCOPE_OUTSIDE_OF_CLOSURE_SCOPE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DebugScopeInfoTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugScopeInfoTestFindInnermostScopeOutsideOfClosureScopeTestVtable {
    pub destroy: unsafe fn(*mut DebugScopeInfoTestFindInnermostScopeOutsideOfClosureScopeTest),
    pub delete: unsafe fn(*mut DebugScopeInfoTestFindInnermostScopeOutsideOfClosureScopeTest),
    pub set_up: unsafe fn(*mut DebugScopeInfoTestFindInnermostScopeOutsideOfClosureScopeTest),
    pub tear_down: unsafe fn(*mut DebugScopeInfoTestFindInnermostScopeOutsideOfClosureScopeTest),
    pub test_body: unsafe fn(*mut DebugScopeInfoTestFindInnermostScopeOutsideOfClosureScopeTest),
    pub setup: unsafe fn(
        *mut DebugScopeInfoTestFindInnermostScopeOutsideOfClosureScopeTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEBUG_SCOPE_INFO_TEST_FIND_INNERMOST_SCOPE_OUTSIDE_OF_CLOSURE_SCOPE_TEST_VTABLE: rt::Const<(
    rt::VTable<DebugScopeInfoTestFindInnermostScopeOutsideOfClosureScopeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DebugScopeInfoTestFindInnermostScopeOutsideOfClosureScopeTestVtable {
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
pub struct DebugScopeInfoTestFindInnermostScopeSwitchStatementTest {
    pub base: DebugScopeInfoTest,
}

rt::derives!(DebugScopeInfoTestFindInnermostScopeSwitchStatementTest, base: DebugScopeInfoTest);

impl DebugScopeInfoTestFindInnermostScopeSwitchStatementTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        // The switch discriminant `tag()` is evaluated outside the switch block
        // scope, so positions inside `tag()` must resolve to `foo` rather than the
        // switch's BLOCK_SCOPE.
        let source = c"function foo() { switch (tag()) { case 0: let a = 1; break; } }".p();
        rt::scoped!(ParsedScript, parsed = self.parse_and_serialize(source));
        let info = <DirectHandle<DebugScriptScopeInfo>>::from_handle(parsed.scope_info);
        let foo = DebugScriptScope::from_index(info, 1);
        assert_true!(
            foo.is_function_scope(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"foo.is_function_scope()",
            1981
        );
        let switch_scope = DebugScriptScope::from_index(info, 2);
        assert_true!(
            switch_scope.is_block_scope(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"switch_scope.is_block_scope()",
            1983
        );
        expect_eq!(
            Ptr::to(&mut switch_scope.start_position()),
            Ptr::to(&mut position_of(source, c"{ case".p())),
            i32,
            i32,
            c"switch_scope.start_position()",
            c"PositionOf(source, \"{ case\")",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            1984
        );
        expect_eq!(
            Ptr::to(&mut find_innermost_scope(foo, position_of(source, c"tag()".p())).scope_index()),
            Ptr::to(&mut foo.scope_index()),
            i32,
            i32,
            c"FindInnermostScope(foo, PositionOf(source, \"tag()\")).scope_index()",
            c"foo.scope_index()",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            1987
        );
        expect_eq_2!(
            Ptr::to(&mut find_innermost_scope(foo, position_of(source, c"let a".p())).scope_index()),
            Ptr::to(&mut switch_scope.scope_index()),
            i32,
            i32,
            c"FindInnermostScope(foo, PositionOf(source, \"let a\")).scope_index()",
            c"switch_scope.scope_index()",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            1989
        );
    }
}

pub static DEBUG_SCOPE_INFO_TEST_FIND_INNERMOST_SCOPE_SWITCH_STATEMENT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_debug_scope_info_test_find_innermost_scope_switch_statement_test_test_info() {
    *DEBUG_SCOPE_INFO_TEST_FIND_INNERMOST_SCOPE_SWITCH_STATEMENT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DebugScopeInfoTest".p(), rt::zeroed!(allocator<i8>))).0), c"FindInnermostScopeSwitchStatement".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1970)).0), get_type_id_debug_scope_info_test(), SuiteApiResolver::<DebugScopeInfoTest>::get_set_up_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 1970), SuiteApiResolver::<DebugScopeInfoTest>::get_tear_down_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 1970), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDebugScopeInfoTestFindInnermostScopeSwitchStatementTest>(TestFactoryImpl::<DebugScopeInfoTestFindInnermostScopeSwitchStatementTest>::new_debug_scope_info_test_find_innermost_scope_switch_statement_test())).0).release().cast())
    };
}

impl DebugScopeInfoTestFindInnermostScopeSwitchStatementTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DebugScopeInfoTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEBUG_SCOPE_INFO_TEST_FIND_INNERMOST_SCOPE_SWITCH_STATEMENT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DebugScopeInfoTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugScopeInfoTestFindInnermostScopeSwitchStatementTestVtable {
    pub destroy: unsafe fn(*mut DebugScopeInfoTestFindInnermostScopeSwitchStatementTest),
    pub delete: unsafe fn(*mut DebugScopeInfoTestFindInnermostScopeSwitchStatementTest),
    pub set_up: unsafe fn(*mut DebugScopeInfoTestFindInnermostScopeSwitchStatementTest),
    pub tear_down: unsafe fn(*mut DebugScopeInfoTestFindInnermostScopeSwitchStatementTest),
    pub test_body: unsafe fn(*mut DebugScopeInfoTestFindInnermostScopeSwitchStatementTest),
    pub setup:
        unsafe fn(*mut DebugScopeInfoTestFindInnermostScopeSwitchStatementTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEBUG_SCOPE_INFO_TEST_FIND_INNERMOST_SCOPE_SWITCH_STATEMENT_TEST_VTABLE: rt::Const<(
    rt::VTable<DebugScopeInfoTestFindInnermostScopeSwitchStatementTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DebugScopeInfoTestFindInnermostScopeSwitchStatementTestVtable {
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
pub struct DebugScopeInfoTestFindEvalOuterScopeNestedBlocksTest {
    pub base: DebugScopeInfoTest,
}

rt::derives!(DebugScopeInfoTestFindEvalOuterScopeNestedBlocksTest, base: DebugScopeInfoTest);

impl DebugScopeInfoTestFindEvalOuterScopeNestedBlocksTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        let inner = self.run_js_js_function(c"function outer(param) {\n  let a = 1;\n  {\n    let b = 2;\n    {\n      let c = 3;\n      return eval('() => param');\n    }\n  }\n}\nouter(10);".p());
        let eval_script = <DirectHandle<Script>>::with_object(
            cast::<Script, HeapObject, _, Tagged<Script>>(inner.shared().script()),
            self.isolate(),
        );
        self.isolate().debug().clear_script_scope_infos();
        let block_c = find_eval_outer_scope(self.isolate(), eval_script);
        assert_true!(
            block_c.base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"block_c.has_value()",
            2012
        );
        expect_true!(
            block_c.arrow_mut_2().is_block_scope(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"block_c->is_block_scope()",
            2013
        );
        assert_eq!(
            Ptr::to(&mut block_c.arrow_mut_2().variable_count()),
            Ptr::to(&mut 1),
            i32,
            i32,
            c"block_c->variable_count()",
            c"1",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            2014
        );
        expect_true!(
            block_c
                .arrow_mut_2()
                .variable(0)
                .name
                .is_equal_to_string_view::<{ EqualityType::WholeString as i32 }>(string_view::of(c"c")),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"block_c->variable(0).name->IsEqualTo(\"c\")",
            2015
        );
        let outer_script = <DirectHandle<Script>>::with_object(
            cast::<Script, HeapObject, _, Tagged<Script>>(eval_script.eval_from_shared().script()),
            self.isolate(),
        );
        expect_eq!(
            Ptr::to(&mut block_c.arrow_mut_2().info().deref()),
            Ptr::to(&mut ensure_debug_script_scope_info(self.isolate(), outer_script).deref()),
            Tagged<DebugScriptScopeInfo>,
            Tagged<DebugScriptScopeInfo>,
            c"*block_c->info()",
            c"*EnsureDebugScriptScopeInfo(isolate(), outer_script)",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            2020
        );
        let block_b = block_c.arrow_mut_2().parent();
        assert_true!(
            block_b.base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"block_b.has_value()",
            2023
        );
        expect_true!(
            block_b.arrow_mut_2().is_block_scope(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"block_b->is_block_scope()",
            2024
        );
        assert_eq!(
            Ptr::to(&mut block_b.arrow_mut_2().variable_count()),
            Ptr::to(&mut 1),
            i32,
            i32,
            c"block_b->variable_count()",
            c"1",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            2025
        );
        expect_true!(
            block_b
                .arrow_mut_2()
                .variable(0)
                .name
                .is_equal_to_string_view::<{ EqualityType::WholeString as i32 }>(string_view::of(c"b")),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"block_b->variable(0).name->IsEqualTo(\"b\")",
            2026
        );
        let fn_outer = block_b.arrow_mut_2().parent();
        assert_true!(
            fn_outer.base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"fn_outer.has_value()",
            2029
        );
        expect_true!(
            fn_outer.arrow_mut_2().is_function_scope(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"fn_outer->is_function_scope()",
            2030
        );
        expect_eq!(
            Ptr::to(&mut fn_outer.arrow_mut_2().start_position()),
            Ptr::to(&mut 14),
            i32,
            i32,
            c"fn_outer->start_position()",
            c"14",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            2031
        );
        let script_scope = fn_outer.arrow_mut_2().parent();
        assert_true!(
            script_scope.base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"script_scope.has_value()",
            2034
        );
        expect_true!(
            script_scope.arrow_mut_2().is_script_scope(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"script_scope->is_script_scope()",
            2035
        );
        expect_false_2!(
            script_scope.arrow_mut_2().parent().base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"script_scope->parent().has_value()",
            2036
        );
    }
}

pub static DEBUG_SCOPE_INFO_TEST_FIND_EVAL_OUTER_SCOPE_NESTED_BLOCKS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_debug_scope_info_test_find_eval_outer_scope_nested_blocks_test_test_info() {
    *DEBUG_SCOPE_INFO_TEST_FIND_EVAL_OUTER_SCOPE_NESTED_BLOCKS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DebugScopeInfoTest".p(), rt::zeroed!(allocator<i8>))).0), c"FindEvalOuterScopeNestedBlocks".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1992)).0), get_type_id_debug_scope_info_test(), SuiteApiResolver::<DebugScopeInfoTest>::get_set_up_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 1992), SuiteApiResolver::<DebugScopeInfoTest>::get_tear_down_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 1992), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDebugScopeInfoTestFindEvalOuterScopeNestedBlocksTest>(TestFactoryImpl::<DebugScopeInfoTestFindEvalOuterScopeNestedBlocksTest>::new_debug_scope_info_test_find_eval_outer_scope_nested_blocks_test())).0).release().cast())
    };
}

impl DebugScopeInfoTestFindEvalOuterScopeNestedBlocksTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DebugScopeInfoTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEBUG_SCOPE_INFO_TEST_FIND_EVAL_OUTER_SCOPE_NESTED_BLOCKS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DebugScopeInfoTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugScopeInfoTestFindEvalOuterScopeNestedBlocksTestVtable {
    pub destroy: unsafe fn(*mut DebugScopeInfoTestFindEvalOuterScopeNestedBlocksTest),
    pub delete: unsafe fn(*mut DebugScopeInfoTestFindEvalOuterScopeNestedBlocksTest),
    pub set_up: unsafe fn(*mut DebugScopeInfoTestFindEvalOuterScopeNestedBlocksTest),
    pub tear_down: unsafe fn(*mut DebugScopeInfoTestFindEvalOuterScopeNestedBlocksTest),
    pub test_body: unsafe fn(*mut DebugScopeInfoTestFindEvalOuterScopeNestedBlocksTest),
    pub setup:
        unsafe fn(*mut DebugScopeInfoTestFindEvalOuterScopeNestedBlocksTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEBUG_SCOPE_INFO_TEST_FIND_EVAL_OUTER_SCOPE_NESTED_BLOCKS_TEST_VTABLE: rt::Const<(
    rt::VTable<DebugScopeInfoTestFindEvalOuterScopeNestedBlocksTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DebugScopeInfoTestFindEvalOuterScopeNestedBlocksTestVtable {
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
pub struct DebugScopeInfoTestFindEvalOuterScopeChainedDirectEvalTest {
    pub base: DebugScopeInfoTest,
}

rt::derives!(DebugScopeInfoTestFindEvalOuterScopeChainedDirectEvalTest, base: DebugScopeInfoTest);

impl DebugScopeInfoTestFindEvalOuterScopeChainedDirectEvalTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        let inner = self.run_js_js_function(c"function outer() {\n  let a = 1;\n  {\n    let b = 2;\n    return eval(\"let c = 3; { let d = 4; eval('() => a'); }\");\n  }\n}\nouter();".p());
        let inner_eval_script = <DirectHandle<Script>>::with_object(
            cast::<Script, HeapObject, _, Tagged<Script>>(inner.shared().script()),
            self.isolate(),
        );
        self.isolate().debug().clear_script_scope_infos();
        let block_d = find_eval_outer_scope(self.isolate(), inner_eval_script);
        assert_true!(
            block_d.base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"block_d.has_value()",
            2056
        );
        expect_true!(
            block_d.arrow_mut_2().is_block_scope(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"block_d->is_block_scope()",
            2057
        );
        assert_eq!(
            Ptr::to(&mut block_d.arrow_mut_2().variable_count()),
            Ptr::to(&mut 1),
            i32,
            i32,
            c"block_d->variable_count()",
            c"1",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            2058
        );
        expect_true!(
            block_d
                .arrow_mut_2()
                .variable(0)
                .name
                .is_equal_to_string_view::<{ EqualityType::WholeString as i32 }>(string_view::of(c"d")),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"block_d->variable(0).name->IsEqualTo(\"d\")",
            2059
        );
        let mid_eval_scope = block_d.arrow_mut_2().parent();
        assert_true!(
            mid_eval_scope.base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"mid_eval_scope.has_value()",
            2062
        );
        expect_true!(
            mid_eval_scope.arrow_mut_2().is_eval_scope(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"mid_eval_scope->is_eval_scope()",
            2063
        );
        expect_false!(
            mid_eval_scope.arrow_mut_2().parent().base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"mid_eval_scope->parent().has_value()",
            2064
        );
        let mid_eval_script = <DirectHandle<Script>>::with_object(
            cast::<Script, HeapObject, _, Tagged<Script>>(inner_eval_script.eval_from_shared().script()),
            self.isolate(),
        );
        let block_b = find_eval_outer_scope(self.isolate(), mid_eval_script);
        assert_true!(
            block_b.base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"block_b.has_value()",
            2070
        );
        expect_true!(
            block_b.arrow_mut_2().is_block_scope(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"block_b->is_block_scope()",
            2071
        );
        assert_eq!(
            Ptr::to(&mut block_b.arrow_mut_2().variable_count()),
            Ptr::to(&mut 1),
            i32,
            i32,
            c"block_b->variable_count()",
            c"1",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            2072
        );
        expect_true!(
            block_b
                .arrow_mut_2()
                .variable(0)
                .name
                .is_equal_to_string_view::<{ EqualityType::WholeString as i32 }>(string_view::of(c"b")),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"block_b->variable(0).name->IsEqualTo(\"b\")",
            2073
        );
        let fn_outer = block_b.arrow_mut_2().parent();
        assert_true!(
            fn_outer.base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"fn_outer.has_value()",
            2076
        );
        expect_true!(
            fn_outer.arrow_mut_2().is_function_scope(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"fn_outer->is_function_scope()",
            2077
        );
        expect_eq_2!(
            Ptr::to(&mut fn_outer.arrow_mut_2().start_position()),
            Ptr::to(&mut 14),
            i32,
            i32,
            c"fn_outer->start_position()",
            c"14",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            2078
        );
    }
}

pub static DEBUG_SCOPE_INFO_TEST_FIND_EVAL_OUTER_SCOPE_CHAINED_DIRECT_EVAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_debug_scope_info_test_find_eval_outer_scope_chained_direct_eval_test_test_info() {
    *DEBUG_SCOPE_INFO_TEST_FIND_EVAL_OUTER_SCOPE_CHAINED_DIRECT_EVAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DebugScopeInfoTest".p(), rt::zeroed!(allocator<i8>))).0), c"FindEvalOuterScopeChainedDirectEval".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2039)).0), get_type_id_debug_scope_info_test(), SuiteApiResolver::<DebugScopeInfoTest>::get_set_up_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 2039), SuiteApiResolver::<DebugScopeInfoTest>::get_tear_down_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 2039), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDebugScopeInfoTestFindEvalOuterScopeChainedDirectEvalTest>(TestFactoryImpl::<DebugScopeInfoTestFindEvalOuterScopeChainedDirectEvalTest>::new_debug_scope_info_test_find_eval_outer_scope_chained_direct_eval_test())).0).release().cast())
    };
}

impl DebugScopeInfoTestFindEvalOuterScopeChainedDirectEvalTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DebugScopeInfoTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEBUG_SCOPE_INFO_TEST_FIND_EVAL_OUTER_SCOPE_CHAINED_DIRECT_EVAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DebugScopeInfoTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugScopeInfoTestFindEvalOuterScopeChainedDirectEvalTestVtable {
    pub destroy: unsafe fn(*mut DebugScopeInfoTestFindEvalOuterScopeChainedDirectEvalTest),
    pub delete: unsafe fn(*mut DebugScopeInfoTestFindEvalOuterScopeChainedDirectEvalTest),
    pub set_up: unsafe fn(*mut DebugScopeInfoTestFindEvalOuterScopeChainedDirectEvalTest),
    pub tear_down: unsafe fn(*mut DebugScopeInfoTestFindEvalOuterScopeChainedDirectEvalTest),
    pub test_body: unsafe fn(*mut DebugScopeInfoTestFindEvalOuterScopeChainedDirectEvalTest),
    pub setup:
        unsafe fn(*mut DebugScopeInfoTestFindEvalOuterScopeChainedDirectEvalTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEBUG_SCOPE_INFO_TEST_FIND_EVAL_OUTER_SCOPE_CHAINED_DIRECT_EVAL_TEST_VTABLE: rt::Const<(
    rt::VTable<DebugScopeInfoTestFindEvalOuterScopeChainedDirectEvalTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DebugScopeInfoTestFindEvalOuterScopeChainedDirectEvalTestVtable {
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
pub struct DebugScopeInfoTestFindEvalOuterScopeTopLevelScriptTest {
    pub base: DebugScopeInfoTest,
}

rt::derives!(DebugScopeInfoTestFindEvalOuterScopeTopLevelScriptTest, base: DebugScopeInfoTest);

impl DebugScopeInfoTestFindEvalOuterScopeTopLevelScriptTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        let inner = self.run_js_js_function(
            c"let top_a = 1;\nlet result;\n{\n  let top_b = 2;\n  result = eval('() => top_a');\n}\nresult;".p(),
        );
        let eval_script = <DirectHandle<Script>>::with_object(
            cast::<Script, HeapObject, _, Tagged<Script>>(inner.shared().script()),
            self.isolate(),
        );
        self.isolate().debug().clear_script_scope_infos();
        let block_b = find_eval_outer_scope(self.isolate(), eval_script);
        assert_true!(
            block_b.base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"block_b.has_value()",
            2097
        );
        expect_true!(
            block_b.arrow_mut_2().is_block_scope(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"block_b->is_block_scope()",
            2098
        );
        assert_eq!(
            Ptr::to(&mut block_b.arrow_mut_2().variable_count()),
            Ptr::to(&mut 1),
            i32,
            i32,
            c"block_b->variable_count()",
            c"1",
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            2099
        );
        expect_true!(
            block_b
                .arrow_mut_2()
                .variable(0)
                .name
                .is_equal_to_string_view::<{ EqualityType::WholeString as i32 }>(string_view::of(c"top_b")),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"block_b->variable(0).name->IsEqualTo(\"top_b\")",
            2100
        );
        let script_scope = block_b.arrow_mut_2().parent();
        assert_true!(
            script_scope.base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"script_scope.has_value()",
            2103
        );
        expect_true!(
            script_scope.arrow_mut_2().is_script_scope(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"script_scope->is_script_scope()",
            2104
        );
        expect_false_2!(
            script_scope.arrow_mut_2().parent().base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"script_scope->parent().has_value()",
            2105
        );
    }
}

pub static DEBUG_SCOPE_INFO_TEST_FIND_EVAL_OUTER_SCOPE_TOP_LEVEL_SCRIPT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_debug_scope_info_test_find_eval_outer_scope_top_level_script_test_test_info() {
    *DEBUG_SCOPE_INFO_TEST_FIND_EVAL_OUTER_SCOPE_TOP_LEVEL_SCRIPT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DebugScopeInfoTest".p(), rt::zeroed!(allocator<i8>))).0), c"FindEvalOuterScopeTopLevelScript".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2081)).0), get_type_id_debug_scope_info_test(), SuiteApiResolver::<DebugScopeInfoTest>::get_set_up_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 2081), SuiteApiResolver::<DebugScopeInfoTest>::get_tear_down_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 2081), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDebugScopeInfoTestFindEvalOuterScopeTopLevelScriptTest>(TestFactoryImpl::<DebugScopeInfoTestFindEvalOuterScopeTopLevelScriptTest>::new_debug_scope_info_test_find_eval_outer_scope_top_level_script_test())).0).release().cast())
    };
}

impl DebugScopeInfoTestFindEvalOuterScopeTopLevelScriptTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DebugScopeInfoTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEBUG_SCOPE_INFO_TEST_FIND_EVAL_OUTER_SCOPE_TOP_LEVEL_SCRIPT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DebugScopeInfoTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugScopeInfoTestFindEvalOuterScopeTopLevelScriptTestVtable {
    pub destroy: unsafe fn(*mut DebugScopeInfoTestFindEvalOuterScopeTopLevelScriptTest),
    pub delete: unsafe fn(*mut DebugScopeInfoTestFindEvalOuterScopeTopLevelScriptTest),
    pub set_up: unsafe fn(*mut DebugScopeInfoTestFindEvalOuterScopeTopLevelScriptTest),
    pub tear_down: unsafe fn(*mut DebugScopeInfoTestFindEvalOuterScopeTopLevelScriptTest),
    pub test_body: unsafe fn(*mut DebugScopeInfoTestFindEvalOuterScopeTopLevelScriptTest),
    pub setup:
        unsafe fn(*mut DebugScopeInfoTestFindEvalOuterScopeTopLevelScriptTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEBUG_SCOPE_INFO_TEST_FIND_EVAL_OUTER_SCOPE_TOP_LEVEL_SCRIPT_TEST_VTABLE: rt::Const<(
    rt::VTable<DebugScopeInfoTestFindEvalOuterScopeTopLevelScriptTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DebugScopeInfoTestFindEvalOuterScopeTopLevelScriptTestVtable {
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
pub struct DebugScopeInfoTestFindEvalOuterScopeNonDirectEvalTest {
    pub base: DebugScopeInfoTest,
}

rt::derives!(DebugScopeInfoTestFindEvalOuterScopeNonDirectEvalTest, base: DebugScopeInfoTest);

impl DebugScopeInfoTestFindEvalOuterScopeNonDirectEvalTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        let regular = self.run_js_js_function(c"(() => 1);".p());
        let regular_script = <DirectHandle<Script>>::with_object(
            cast::<Script, HeapObject, _, Tagged<Script>>(regular.shared().script()),
            self.isolate(),
        );
        expect_false!(
            find_eval_outer_scope(self.isolate(), regular_script).base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"FindEvalOuterScope(isolate(), regular_script).has_value()",
            2113
        );
        let indirect_eval = self.run_js_js_function(c"(0, eval)('(() => 1)');".p());
        let indirect_eval_script = <DirectHandle<Script>>::with_object(
            cast::<Script, HeapObject, _, Tagged<Script>>(indirect_eval.shared().script()),
            self.isolate(),
        );
        expect_false!(
            find_eval_outer_scope(self.isolate(), indirect_eval_script).base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"FindEvalOuterScope(isolate(), indirect_eval_script).has_value()",
            2119
        );
        let fn_ctor = self.run_js_js_function(c"new Function('return () => 1;')();".p());
        let fn_ctor_script = <DirectHandle<Script>>::with_object(
            cast::<Script, HeapObject, _, Tagged<Script>>(fn_ctor.shared().script()),
            self.isolate(),
        );
        expect_false_2!(
            find_eval_outer_scope(self.isolate(), fn_ctor_script).base.has_value_2(),
            c"../../test/unittests/debug/debug-scope-info-unittest.cc",
            c"FindEvalOuterScope(isolate(), fn_ctor_script).has_value()",
            2125
        );
    }
}

pub static DEBUG_SCOPE_INFO_TEST_FIND_EVAL_OUTER_SCOPE_NON_DIRECT_EVAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_debug_scope_info_test_find_eval_outer_scope_non_direct_eval_test_test_info() {
    *DEBUG_SCOPE_INFO_TEST_FIND_EVAL_OUTER_SCOPE_NON_DIRECT_EVAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DebugScopeInfoTest".p(), rt::zeroed!(allocator<i8>))).0), c"FindEvalOuterScopeNonDirectEval".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2108)).0), get_type_id_debug_scope_info_test(), SuiteApiResolver::<DebugScopeInfoTest>::get_set_up_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 2108), SuiteApiResolver::<DebugScopeInfoTest>::get_tear_down_case_or_suite(c"../../test/unittests/debug/debug-scope-info-unittest.cc".p(), 2108), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDebugScopeInfoTestFindEvalOuterScopeNonDirectEvalTest>(TestFactoryImpl::<DebugScopeInfoTestFindEvalOuterScopeNonDirectEvalTest>::new_debug_scope_info_test_find_eval_outer_scope_non_direct_eval_test())).0).release().cast())
    };
}

impl DebugScopeInfoTestFindEvalOuterScopeNonDirectEvalTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DebugScopeInfoTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEBUG_SCOPE_INFO_TEST_FIND_EVAL_OUTER_SCOPE_NON_DIRECT_EVAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DebugScopeInfoTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugScopeInfoTestFindEvalOuterScopeNonDirectEvalTestVtable {
    pub destroy: unsafe fn(*mut DebugScopeInfoTestFindEvalOuterScopeNonDirectEvalTest),
    pub delete: unsafe fn(*mut DebugScopeInfoTestFindEvalOuterScopeNonDirectEvalTest),
    pub set_up: unsafe fn(*mut DebugScopeInfoTestFindEvalOuterScopeNonDirectEvalTest),
    pub tear_down: unsafe fn(*mut DebugScopeInfoTestFindEvalOuterScopeNonDirectEvalTest),
    pub test_body: unsafe fn(*mut DebugScopeInfoTestFindEvalOuterScopeNonDirectEvalTest),
    pub setup:
        unsafe fn(*mut DebugScopeInfoTestFindEvalOuterScopeNonDirectEvalTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEBUG_SCOPE_INFO_TEST_FIND_EVAL_OUTER_SCOPE_NON_DIRECT_EVAL_TEST_VTABLE: rt::Const<(
    rt::VTable<DebugScopeInfoTestFindEvalOuterScopeNonDirectEvalTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DebugScopeInfoTestFindEvalOuterScopeNonDirectEvalTestVtable {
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
