// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/regress/regress-568831099-unittest.cc

use crate::include::v8_context::Context;
use crate::include::v8_data::Data;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_primitive::String_;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_value::Value;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{make_unique_T_712, unique_ptr_b6ed};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::opaque::{CreateSourcePositionsTag, HeapObjectSizeTag};
use crate::src::api::api::Utils;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::globals::{NO_PARSE_RESTRICTION, ONLY_SINGLE_FUNCTION_LITERAL, kFunctionLiteralIdTopLevel};
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::objects::casting::{
    internal_Cast_T_SourceLocation_520_cef79, internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15,
};
use crate::src::objects::feedback_vector::{FeedbackMetadata, FeedbackVector};
use crate::src::objects::fixed_array::TaggedArrayBase_WeakFixedArray_MaybeObject;
use crate::src::objects::function_syntax_kind::function_syntax_kind;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::objects::Object;
use crate::src::objects::script::{Script, script_compilation_kind};
use crate::src::objects::shared_function_info::{IsCompiledScope, SharedFunctionInfo};
use crate::src::objects::tagged::{Tagged_HeapObject, internal_Tagged_351e1};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::union::Union_BytecodeArray_0e2d;
use crate::src::parsing::parse_info::UnoptimizedCompileFlags;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_TestWithContext;
use crate::test_::unittests::test_utils::{
    WithContextMixin, WithDefaultPlatformMixin, WithIsolateMixin_TestWithPlatform, WithIsolateScopeMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver_TestWithContext, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Regress568831099Test_ReparseFunctionConstructorToplevel_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Regress568831099Test_ReparseFunctionConstructorToplevel_Test_vtable {
    pub destroy: unsafe fn(*mut Regress568831099Test_ReparseFunctionConstructorToplevel_Test),
    pub delete: unsafe fn(*mut Regress568831099Test_ReparseFunctionConstructorToplevel_Test),
    pub SetUp: unsafe fn(*mut Regress568831099Test_ReparseFunctionConstructorToplevel_Test),
    pub TearDown: unsafe fn(*mut Regress568831099Test_ReparseFunctionConstructorToplevel_Test),
    pub TestBody: unsafe fn(*mut Regress568831099Test_ReparseFunctionConstructorToplevel_Test),
    pub Setup: unsafe fn(
        *mut Regress568831099Test_ReparseFunctionConstructorToplevel_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Regress568831099Test_ReparseFunctionConstructorToplevel_Test_VTABLE: rt::Const<(
    rt::VTable<Regress568831099Test_ReparseFunctionConstructorToplevel_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Regress568831099Test_ReparseFunctionConstructorToplevel_Test_vtable {
        destroy: Regress568831099Test_ReparseFunctionConstructorToplevel_Test::dtor,
        delete: |p0| unsafe {
            Regress568831099Test_ReparseFunctionConstructorToplevel_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: Regress568831099Test_ReparseFunctionConstructorToplevel_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl Regress568831099Test_ReparseFunctionConstructorToplevel_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const Regress568831099Test_ReparseFunctionConstructorToplevel_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"var anonymous = 40;\nvar fn = new Function('a', 'if (a === 0) { anonymous; a.x } a.s = 1; return a.s + anonymous;');\nfor (var i = 0; i < 20; i++) fn({s: 0});\n".as_ptr());
        let global = Context::Global(Local::<Context>::op_arrow(&WithContextMixin::<
            WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        >::context::<WithDefaultPlatformMixin<Test>>(
            this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        )));
        let fn_ = internal_Cast_T_SourceLocation_520_cef79::<Object, JSFunction>(
            Utils::OpenDirectHandle_Data_ptr(
                Local::<Value>::op_deref(&MaybeLocal::<Value>::ToLocalChecked(
                    &mut crate::include::v8_object::Object::Get_Local_Context_Local_Value(
                        Local::<crate::include::v8_object::Object>::op_arrow(&raw const global),
                        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                            WithDefaultPlatformMixin<Test>,
                        >(
                            this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                        ),
                        Local::<Value>::new_T_373::<String_>(
                            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                                c"fn".as_ptr(),
                            ),
                        ),
                    ),
                )) as *const Data,
                false,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        let inner_sfi = Handle::<SharedFunctionInfo>::internal_new_T_Isolate_ptr_8d6f3(
            JSFunction::shared(fn_.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let script = DirectHandle::<Script>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Script>(
                SharedFunctionInfo::script(inner_sfi.internal_op_arrow_const_e867b().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b08af(
                &raw mut gtest_ar,
                c"script->compilation_kind()".as_ptr(),
                c"Script::CompilationKind::kFunctionConstructor".as_ptr(),
                &Script::compilation_kind(script.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                &script_compilation_kind::kFunctionConstructor,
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
                        c"../../test/unittests/regress/regress-568831099-unittest.cc".as_ptr(),
                        37,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_11ad(
                &raw mut gtest_ar,
                c"inner_sfi->syntax_kind()".as_ptr(),
                c"FunctionSyntaxKind::kAnonymousExpression".as_ptr(),
                &SharedFunctionInfo::syntax_kind(inner_sfi.internal_op_arrow_const_e867b().op_arrow()),
                &function_syntax_kind::kAnonymousExpression,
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
                        c"../../test/unittests/regress/regress-568831099-unittest.cc".as_ptr(),
                        38,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        let expected_slot_count = FeedbackMetadata::slot_count(
            SharedFunctionInfo::feedback_metadata(inner_sfi.internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(JSFunction::has_feedback_vector(
                    fn_.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_10, string);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_9.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/regress/regress-568831099-unittest.cc".as_ptr(),
                            __size_: 58,
                            _of: std::marker::PhantomData,
                        },
                        41,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_10.p(),
                                &raw const gtest_are_.assertion_result,
                                c"fn->has_feedback_vector()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_10.live()
                        }),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"static_cast<int>(fn->feedback_vector()->length().value())".as_ptr(),
                c"expected_slot_count".as_ptr(),
                &(*StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FeedbackVector::length(
                    JSFunction::feedback_vector(fn_.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
                )) as i32),
                &raw const expected_slot_count,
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
                        c"../../test/unittests/regress/regress-568831099-unittest.cc".as_ptr(),
                        43,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        let maybe_toplevel = TaggedArrayBase_WeakFixedArray_MaybeObject::internal_get_u32_const_15473(
            Script::infos(script.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow()
                as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
            kFunctionLiteralIdTopLevel as u32,
        );
        let toplevel_sfi = Handle::<SharedFunctionInfo>::internal_new_T_Isolate_ptr_8d6f3(
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<SharedFunctionInfo>(
                maybe_toplevel.base.GetHeapObjectAssumeWeak::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(),
                SourceLocation::CurrentIfDebug(),
            ),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SharedFunctionInfo::is_toplevel(
                    toplevel_sfi.internal_op_arrow_const_e867b().op_arrow(),
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_17, string);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_16.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/regress/regress-568831099-unittest.cc".as_ptr(),
                            __size_: 58,
                            _of: std::marker::PhantomData,
                        },
                        50,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_17.p(),
                                &raw const gtest_are_.assertion_result,
                                c"toplevel_sfi->is_toplevel()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_17.live()
                        }),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
                return;
            }
        }
        // Top-level compiles for kFunctionConstructor scripts must restore the
        // ONLY_SINGLE_FUNCTION_LITERAL parse restriction, while inner function
        // compiles must not.
        let toplevel_flags = UnoptimizedCompileFlags::ForFunctionCompile(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            toplevel_sfi.internal_op_deref_const_a21ff(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ParseRestriction_9a17(
                &raw mut gtest_ar,
                c"toplevel_flags.parse_restriction()".as_ptr(),
                c"ONLY_SINGLE_FUNCTION_LITERAL".as_ptr(),
                &toplevel_flags.parse_restriction(),
                &ONLY_SINGLE_FUNCTION_LITERAL,
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_18, Message);
                    rt::temp!(t_20, AssertHelper);
                    Message::ctor(t_18.p());
                    let a_19 = t_18.live() as *const Message;
                    AssertHelper::ctor(
                        t_20.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/regress/regress-568831099-unittest.cc".as_ptr(),
                        57,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_20.live(), a_19);
                }
            }
        }
        let inner_flags = UnoptimizedCompileFlags::ForFunctionCompile(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            inner_sfi.internal_op_deref_const_a21ff(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ParseRestriction_9a17(
                &raw mut gtest_ar,
                c"inner_flags.parse_restriction()".as_ptr(),
                c"NO_PARSE_RESTRICTION".as_ptr(),
                &inner_flags.parse_restriction(),
                &NO_PARSE_RESTRICTION,
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor(
                        t_23.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/regress/regress-568831099-unittest.cc".as_ptr(),
                        61,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
            }
        }
        // Exercise source position collection on the top-level SFI while compiled.
        SharedFunctionInfo::EnsureSourcePositionsAvailable(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(toplevel_sfi),
        );
        // Flush bytecode from both the top-level SFI and the inner function SFI,
        // while `fn` keeps its FeedbackVector.
        if SharedFunctionInfo::CanDiscardCompiled(
            toplevel_sfi.internal_op_arrow_const_e867b().op_arrow(),
            std::ptr::null_mut::<internal_Tagged_351e1<Union_BytecodeArray_0e2d, Tagged_HeapObject>>(),
        ) {
            SharedFunctionInfo::DiscardCompiled(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(toplevel_sfi),
            );
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SharedFunctionInfo::CanDiscardCompiled(
                    inner_sfi.internal_op_arrow_const_e867b().op_arrow(),
                    std::ptr::null_mut::<internal_Tagged_351e1<Union_BytecodeArray_0e2d, Tagged_HeapObject>>(),
                )),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_24, Message);
                    rt::temp!(t_27, string);
                    rt::temp!(t_26, AssertHelper);
                    Message::ctor(t_24.p());
                    let a_25 = t_24.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_26.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/regress/regress-568831099-unittest.cc".as_ptr(),
                            __size_: 58,
                            _of: std::marker::PhantomData,
                        },
                        71,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_27.p(),
                                &raw const gtest_are_.assertion_result,
                                c"inner_sfi->CanDiscardCompiled()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_27.live()
                        }),
                    );
                    AssertHelper::op_assign(t_26.live(), a_25);
                }
                return;
            }
        }
        SharedFunctionInfo::DiscardCompiled(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(inner_sfi),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SharedFunctionInfo::is_compiled(
                    toplevel_sfi.internal_op_arrow_const_e867b().op_arrow(),
                )),
                expected_result: false,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_28, Message);
                    rt::temp!(t_31, string);
                    rt::temp!(t_30, AssertHelper);
                    Message::ctor(t_28.p());
                    let a_29 = t_28.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_30.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/regress/regress-568831099-unittest.cc".as_ptr(),
                            __size_: 58,
                            _of: std::marker::PhantomData,
                        },
                        73,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_31.p(),
                                &raw const gtest_are_.assertion_result,
                                c"toplevel_sfi->is_compiled()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_31.live()
                        }),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SharedFunctionInfo::is_compiled(
                    inner_sfi.internal_op_arrow_const_e867b().op_arrow(),
                )),
                expected_result: false,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_32, Message);
                    rt::temp!(t_35, string);
                    rt::temp!(t_34, AssertHelper);
                    Message::ctor(t_32.p());
                    let a_33 = t_32.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_34.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/regress/regress-568831099-unittest.cc".as_ptr(),
                            __size_: 58,
                            _of: std::marker::PhantomData,
                        },
                        74,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_35.p(),
                                &raw const gtest_are_.assertion_result,
                                c"inner_sfi->is_compiled()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_35.live()
                        }),
                    );
                    AssertHelper::op_assign(t_34.live(), a_33);
                }
                return;
            }
        }
        // Recompiling the top-level SFI also eagerly recompiles the parenthesized
        // `(function anonymous(...) { ... })` inner SFI. It must still be parsed as
        // an anonymous dynamic function declaration rather than a named function
        // expression.
        let mut is_compiled_scope = IsCompiledScope::new();
        SharedFunctionInfo::EnsureBytecodeArrayAvailable(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            toplevel_sfi,
            &raw mut is_compiled_scope,
            StrongAlias::<CreateSourcePositionsTag, bool>::base_new_T_68e01(true),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SharedFunctionInfo::is_compiled(
                    toplevel_sfi.internal_op_arrow_const_e867b().op_arrow(),
                )),
                expected_result: true,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_36, Message);
                    rt::temp!(t_39, string);
                    rt::temp!(t_38, AssertHelper);
                    Message::ctor(t_36.p());
                    let a_37 = t_36.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_38.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/regress/regress-568831099-unittest.cc".as_ptr(),
                            __size_: 58,
                            _of: std::marker::PhantomData,
                        },
                        84,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_39.p(),
                                &raw const gtest_are_.assertion_result,
                                c"toplevel_sfi->is_compiled()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_39.live()
                        }),
                    );
                    AssertHelper::op_assign(t_38.live(), a_37);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SharedFunctionInfo::is_compiled(
                    inner_sfi.internal_op_arrow_const_e867b().op_arrow(),
                )),
                expected_result: true,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_40, Message);
                    rt::temp!(t_43, string);
                    rt::temp!(t_42, AssertHelper);
                    Message::ctor(t_40.p());
                    let a_41 = t_40.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_42.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/regress/regress-568831099-unittest.cc".as_ptr(),
                            __size_: 58,
                            _of: std::marker::PhantomData,
                        },
                        85,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_43.p(),
                                &raw const gtest_are_.assertion_result,
                                c"inner_sfi->is_compiled()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_43.live()
                        }),
                    );
                    AssertHelper::op_assign(t_42.live(), a_41);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_11ad(
                &raw mut gtest_ar,
                c"inner_sfi->syntax_kind()".as_ptr(),
                c"FunctionSyntaxKind::kAnonymousExpression".as_ptr(),
                &SharedFunctionInfo::syntax_kind(inner_sfi.internal_op_arrow_const_e867b().op_arrow()),
                &function_syntax_kind::kAnonymousExpression,
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_44, Message);
                    rt::temp!(t_46, AssertHelper);
                    Message::ctor(t_44.p());
                    let a_45 = t_44.live() as *const Message;
                    AssertHelper::ctor(
                        t_46.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/regress/regress-568831099-unittest.cc".as_ptr(),
                        86,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_46.live(), a_45);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"inner_sfi->feedback_metadata()->slot_count()".as_ptr(),
                c"expected_slot_count".as_ptr(),
                &FeedbackMetadata::slot_count(
                    SharedFunctionInfo::feedback_metadata(inner_sfi.internal_op_arrow_const_e867b().op_arrow())
                        .op_arrow(),
                ),
                &raw const expected_slot_count,
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_47, Message);
                    rt::temp!(t_49, AssertHelper);
                    Message::ctor(t_47.p());
                    let a_48 = t_47.live() as *const Message;
                    AssertHelper::ctor(
                        t_49.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/regress/regress-568831099-unittest.cc".as_ptr(),
                        87,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_49.live(), a_48);
                }
            }
        }
        let result = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"fn({s: 0})".as_ptr(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"result->Int32Value(context()).FromJust()".as_ptr(),
                c"41".as_ptr(),
                &Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
                    Local::<Value>::op_arrow(&raw const result),
                    WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                        WithDefaultPlatformMixin<Test>,
                    >(
                        this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                    ),
                )),
                &41,
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_50, Message);
                    rt::temp!(t_52, AssertHelper);
                    Message::ctor(t_50.p());
                    let a_51 = t_50.live() as *const Message;
                    AssertHelper::ctor(
                        t_52.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/regress/regress-568831099-unittest.cc".as_ptr(),
                        90,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_52.live(), a_51);
                }
            }
        }
    }
}

pub static Regress568831099Test_ReparseFunctionConstructorToplevel_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_Regress568831099Test_ReparseFunctionConstructorToplevel_Test_test_info_() {
    *Regress568831099Test_ReparseFunctionConstructorToplevel_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b6ed);
        string::ctor_0(t_1.p(), c"Regress568831099Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReparseFunctionConstructorToplevel".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/regress/regress-568831099-unittest.cc".as_ptr(),
                21,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/regress/regress-568831099-unittest.cc".as_ptr(),
                21,
            ),
            unique_ptr_b6ed::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<Regress568831099Test_ReparseFunctionConstructorToplevel_Test>,
                >(TestFactoryImpl::<
                    Regress568831099Test_ReparseFunctionConstructorToplevel_Test,
                >::internal_new_06002());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Regress568831099Test_ReparseFunctionConstructorToplevel_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}
