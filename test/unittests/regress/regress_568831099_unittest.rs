// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/regress/regress-568831099-unittest.cc

use crate::include::v8_object;
use crate::include::v8_context::Context;
use crate::include::v8_data::Data;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_value::Value;
use crate::lib::memory::{UniquePtrRegress568831099TestReparseFunctionConstructorToplevelTest, allocator, make_unique};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::opaque::{CreateSourcePositionsTag, HeapObjectSizeTag};
use crate::src::api::api::Utils;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::globals::{FUNCTION_LITERAL_ID_TOP_LEVEL, ParseRestriction};
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::objects::casting::cast;
use crate::src::objects::feedback_vector::{FeedbackMetadata, FeedbackVector};
use crate::src::objects::fixed_array::{TaggedArrayBase, WeakFixedArray};
use crate::src::objects::function_syntax_kind::FunctionSyntaxKind;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::objects::Object;
use crate::src::objects::script::{CompilationKind, Script};
use crate::src::objects::shared_function_info::{IsCompiledScope, SharedFunctionInfo};
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedUnion};
use crate::src::objects::union::{UnionHeapObject, UnionInterpreterData};
use crate::src::parsing::parse_info::UnoptimizedCompileFlags;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_context;
use crate::test_::unittests::test_utils::{
    WithContextMixinVtable, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
    WithIsolateScopeMixinVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolverTestWithContext, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Regress568831099TestReparseFunctionConstructorToplevelTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl Regress568831099TestReparseFunctionConstructorToplevelTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"var anonymous = 40;\nvar fn = new Function('a', 'if (a === 0) { anonymous; a.x } a.s = 1; return a.s + anonymous;');\nfor (var i = 0; i < 20; i++) fn({s: 0});\n".as_ptr());
        let global = Context::global(Local::<Context>::arrow(&WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::context(
            this as *const WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        )));
        let fn_ =
            cast::<DirectHandle<Object>, DirectHandle<JSFunction>, JSFunction, Object>(Utils::open_direct_handle_data(
                Local::<Value>::deref(&MaybeLocal::<Value>::to_local_checked(&mut v8_object::Object::get(
                    Local::<v8_object::Object>::arrow(&raw const global),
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
                        c"fn".as_ptr(),
                    )),
                ))) as *const Data,
            ));
        let inner_sfi = Handle::<SharedFunctionInfo>::with_object(JSFunction::shared(fn_.arrow().arrow().arrow()), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>));
        let script = DirectHandle::<Script>::with_object(cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(SharedFunctionInfo::script(inner_sfi.arrow().arrow())), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<CompilationKind, CompilationKind>(
                &raw mut gtest_ar,
                c"script->compilation_kind()".as_ptr(),
                c"Script::CompilationKind::kFunctionConstructor".as_ptr(),
                &Script::compilation_kind(script.arrow().arrow().arrow()),
                &CompilationKind::FunctionConstructor,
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
                        c"../../test/unittests/regress/regress-568831099-unittest.cc".as_ptr(),
                        37,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<FunctionSyntaxKind, FunctionSyntaxKind>(
                &raw mut gtest_ar,
                c"inner_sfi->syntax_kind()".as_ptr(),
                c"FunctionSyntaxKind::kAnonymousExpression".as_ptr(),
                &SharedFunctionInfo::syntax_kind(inner_sfi.arrow().arrow()),
                &FunctionSyntaxKind::AnonymousExpression,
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
                        c"../../test/unittests/regress/regress-568831099-unittest.cc".as_ptr(),
                        38,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let expected_slot_count =
            FeedbackMetadata::slot_count(SharedFunctionInfo::feedback_metadata(inner_sfi.arrow().arrow()).arrow());
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(JSFunction::has_feedback_vector(
                        fn_.arrow().arrow().arrow()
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
                            __data: c"../../test/unittests/regress/regress-568831099-unittest.cc".as_ptr(),
                            __size: 58,
                            _of: std::marker::PhantomData,
                        },
                        41,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"fn->has_feedback_vector()".as_ptr(),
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
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"static_cast<int>(fn->feedback_vector()->length().value())".as_ptr(),
                c"expected_slot_count".as_ptr(),
                &(*StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FeedbackVector::length(
                    JSFunction::feedback_vector(fn_.arrow().arrow().arrow()).arrow(),
                )) as i32),
                &raw const expected_slot_count,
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
                        c"../../test/unittests/regress/regress-568831099-unittest.cc".as_ptr(),
                        43,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let maybe_toplevel = <TaggedArrayBase<WeakFixedArray, UnionHeapObject>>::get_u32_2(
            Script::infos(script.arrow().arrow().arrow()).arrow()
                as *const TaggedArrayBase<WeakFixedArray, UnionHeapObject>,
            FUNCTION_LITERAL_ID_TOP_LEVEL as u32,
        );
        let toplevel_sfi = Handle::<SharedFunctionInfo>::with_object(cast::<TaggedHeapObject, Tagged<SharedFunctionInfo>, SharedFunctionInfo, HeapObject>(maybe_toplevel.base.get_heap_object_assume_weak()), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SharedFunctionInfo::is_toplevel(
                        toplevel_sfi.arrow().arrow()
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
                            __data: c"../../test/unittests/regress/regress-568831099-unittest.cc".as_ptr(),
                            __size: 58,
                            _of: std::marker::PhantomData,
                        },
                        50,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"toplevel_sfi->is_toplevel()".as_ptr(),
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
        // Top-level compiles for FunctionConstructor scripts must restore the
        // ONLY_SINGLE_FUNCTION_LITERAL parse restriction, while inner function
        // compiles must not.
        let toplevel_flags = UnoptimizedCompileFlags::for_function_compile(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), toplevel_sfi.deref());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ParseRestriction, ParseRestriction>(
                &raw mut gtest_ar,
                c"toplevel_flags.parse_restriction()".as_ptr(),
                c"ONLY_SINGLE_FUNCTION_LITERAL".as_ptr(),
                &toplevel_flags.parse_restriction(),
                &ParseRestriction::ONLY_SINGLE_FUNCTION_LITERAL,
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
                        c"../../test/unittests/regress/regress-568831099-unittest.cc".as_ptr(),
                        57,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let inner_flags = UnoptimizedCompileFlags::for_function_compile(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), inner_sfi.deref());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ParseRestriction, ParseRestriction>(
                &raw mut gtest_ar,
                c"inner_flags.parse_restriction()".as_ptr(),
                c"NO_PARSE_RESTRICTION".as_ptr(),
                &inner_flags.parse_restriction(),
                &ParseRestriction::NO_PARSE_RESTRICTION,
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
                        c"../../test/unittests/regress/regress-568831099-unittest.cc".as_ptr(),
                        61,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Exercise source position collection on the top-level SFI while compiled.
        SharedFunctionInfo::ensure_source_positions_available(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<SharedFunctionInfo>::from_handle(toplevel_sfi));
        // Flush bytecode from both the top-level SFI and the inner function SFI,
        // while `fn` keeps its FeedbackVector.
        if SharedFunctionInfo::can_discard_compiled(
            toplevel_sfi.arrow().arrow(),
            std::ptr::null_mut::<TaggedUnion<UnionInterpreterData>>(),
        ) {
            SharedFunctionInfo::discard_compiled(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<SharedFunctionInfo>::from_handle(toplevel_sfi));
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SharedFunctionInfo::can_discard_compiled(
                        inner_sfi.arrow().arrow(),
                        std::ptr::null_mut::<TaggedUnion<UnionInterpreterData>>()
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
                            __data: c"../../test/unittests/regress/regress-568831099-unittest.cc".as_ptr(),
                            __size: 58,
                            _of: std::marker::PhantomData,
                        },
                        71,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"inner_sfi->CanDiscardCompiled()".as_ptr(),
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
        SharedFunctionInfo::discard_compiled(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<SharedFunctionInfo>::from_handle(inner_sfi));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SharedFunctionInfo::is_compiled(
                        toplevel_sfi.arrow().arrow()
                    )),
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
                            __data: c"../../test/unittests/regress/regress-568831099-unittest.cc".as_ptr(),
                            __size: 58,
                            _of: std::marker::PhantomData,
                        },
                        73,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"toplevel_sfi->is_compiled()".as_ptr(),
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
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SharedFunctionInfo::is_compiled(
                        inner_sfi.arrow().arrow()
                    )),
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
                            __data: c"../../test/unittests/regress/regress-568831099-unittest.cc".as_ptr(),
                            __size: 58,
                            _of: std::marker::PhantomData,
                        },
                        74,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"inner_sfi->is_compiled()".as_ptr(),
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
        // Recompiling the top-level SFI also eagerly recompiles the parenthesized
        // `(function anonymous(...) { ... })` inner SFI. It must still be parsed as
        // an anonymous dynamic function declaration rather than a named function
        // expression.
        let mut is_compiled_scope = IsCompiledScope::new();
        SharedFunctionInfo::ensure_bytecode_array_available(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), toplevel_sfi, &raw mut is_compiled_scope, StrongAlias::<CreateSourcePositionsTag, bool>::from_move(true));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SharedFunctionInfo::is_compiled(
                        toplevel_sfi.arrow().arrow()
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
                            __data: c"../../test/unittests/regress/regress-568831099-unittest.cc".as_ptr(),
                            __size: 58,
                            _of: std::marker::PhantomData,
                        },
                        84,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"toplevel_sfi->is_compiled()".as_ptr(),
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
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SharedFunctionInfo::is_compiled(
                        inner_sfi.arrow().arrow()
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
                            __data: c"../../test/unittests/regress/regress-568831099-unittest.cc".as_ptr(),
                            __size: 58,
                            _of: std::marker::PhantomData,
                        },
                        85,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"inner_sfi->is_compiled()".as_ptr(),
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
            EqHelper::compare::<FunctionSyntaxKind, FunctionSyntaxKind>(
                &raw mut gtest_ar,
                c"inner_sfi->syntax_kind()".as_ptr(),
                c"FunctionSyntaxKind::kAnonymousExpression".as_ptr(),
                &SharedFunctionInfo::syntax_kind(inner_sfi.arrow().arrow()),
                &FunctionSyntaxKind::AnonymousExpression,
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
                        c"../../test/unittests/regress/regress-568831099-unittest.cc".as_ptr(),
                        86,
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
                c"inner_sfi->feedback_metadata()->slot_count()".as_ptr(),
                c"expected_slot_count".as_ptr(),
                &FeedbackMetadata::slot_count(SharedFunctionInfo::feedback_metadata(inner_sfi.arrow().arrow()).arrow()),
                &raw const expected_slot_count,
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
                        c"../../test/unittests/regress/regress-568831099-unittest.cc".as_ptr(),
                        87,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let result =
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"fn({s: 0})".as_ptr(),
            );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"result->Int32Value(context()).FromJust()".as_ptr(),
                c"41".as_ptr(),
                &Maybe::<i32>::from_just_mut(&mut Value::int32_value(
                    Local::<Value>::arrow(&raw const result),
                    WithContextMixinVtable::<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >::context(
                        this as *const WithContextMixinVtable<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >,
                    ),
                )),
                &41,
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
                        c"../../test/unittests/regress/regress-568831099-unittest.cc".as_ptr(),
                        90,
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
        rt::temp!(t_4, UniquePtrRegress568831099TestReparseFunctionConstructorToplevelTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"Regress568831099Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ReparseFunctionConstructorToplevel".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/regress/regress-568831099-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    21,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/regress/regress-568831099-unittest.cc".as_ptr(),
                21,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/regress/regress-568831099-unittest.cc".as_ptr(),
                21,
            ),
            UniquePtrRegress568831099TestReparseFunctionConstructorToplevelTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<Regress568831099TestReparseFunctionConstructorToplevelTest>,
                >(TestFactoryImplVtable::<
                    Regress568831099TestReparseFunctionConstructorToplevelTest,
                >::new_regress568831099_test_reparse_function_constructor_toplevel_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Regress568831099TestReparseFunctionConstructorToplevelTest {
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
            &raw const REGRESS568831099_TEST_REPARSE_FUNCTION_CONSTRUCTOR_TOPLEVEL_TEST_VTABLE.0.0.slots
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
    type_info: std::ptr::null(),
    slots: Regress568831099TestReparseFunctionConstructorToplevelTestVtable {
        destroy: Regress568831099TestReparseFunctionConstructorToplevelTest::destroy,
        delete: |p0| unsafe {
            Regress568831099TestReparseFunctionConstructorToplevelTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: Regress568831099TestReparseFunctionConstructorToplevelTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
