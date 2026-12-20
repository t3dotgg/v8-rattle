// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/interpreter/bytecode-array-builder-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    make_unique_T_712, unique_ptr_0436, unique_ptr_079e, unique_ptr_2bf4, unique_ptr_3d8c, unique_ptr_52a0,
    unique_ptr_6ded, unique_ptr_ea0f, unique_ptr_fcdb, unique_ptr_feb3,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::vector_i32;
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::opaque::HeapObjectSizeTag;
use crate::src::ast::ast_value_factory::AstValueFactory;
use crate::src::ast::scopes::{DeclarationScope, Scope};
use crate::src::ast::variables::Variable;
use crate::src::base::flags::Flags;
use crate::src::base::logging::{
    V8_Fatal, base_CmpEQImpl_T_T_424_2e9a3, base_CmpEQImpl_T_T_424_3247d, base_CmpEQImpl_T_T_424_52daf,
    base_CmpEQImpl_T_T_424_88ed3, base_CmpEQImpl_T_i32_455_c5fa3,
};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::codegen::bailout_reason::abort_reason;
use crate::src::codegen::source_position_table::SourcePositionTableBuilder;
use crate::src::common::globals::{
    CONTEXT, FUNCTION_SCOPE, NORMAL_VARIABLE, add_string_constant_and_internalize_variant, allocation_type,
    context_mode, create_arguments_type, define_keyed_own_property_flag, define_keyed_own_property_in_literal_flag,
    is_static_flag, kCreatedInitialized, kFeedbackIsEmbedded, kNotAssigned, kRelaxedStore, kSystemPointerSize,
    language_mode, lookup_hoisting_mode, repl_mode, typeof_mode, variable_mode,
};
use crate::src::copies::base::logging::CmpEQImpl_Tagged_Object_ref_Tagged_Smi_ref;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::DirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::interpreter::bytecode_array_builder::{BytecodeArrayBuilder, bytecode_array_builder_to_boolean_mode};
use crate::src::interpreter::bytecode_array_iterator::{
    BytecodeArrayIterator, JumpTableTargetOffsets, JumpTableTargetOffsets_iterator,
};
use crate::src::interpreter::bytecode_flags_and_tokens::{CreateClosureFlags, test_type_of_flags_literal_flag};
use crate::src::interpreter::bytecode_label::{BytecodeLabel, BytecodeLoopHeader};
use crate::src::interpreter::bytecode_operands::operand_scale;
use crate::src::interpreter::bytecode_register::{Register, RegisterList};
use crate::src::interpreter::bytecode_register_allocator::BytecodeRegisterAllocator;
use crate::src::interpreter::bytecodes::{Bytecodes, bytecode};
use crate::src::numbers::hash_seed::HashSeed;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::contexts::Context;
use crate::src::objects::feedback_vector::FeedbackVectorSpec;
use crate::src::objects::fixed_array_base::TrustedFixedArrayBase;
use crate::src::objects::scope_info::{ScopeInfo, ScopeInfo_Flags};
use crate::src::objects::smi::Smi;
use crate::src::parsing::token::Token;
use crate::src::runtime::runtime::Runtime;
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::CmpHelperGE_i32_i32;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_BytecodeArrayBuilderTest;
use crate::test_::unittests::interpreter::bytecode_utils::BytecodeUtils;
use crate::test_::unittests::test_utils::{
    TestWithIsolateAndZone, WithDefaultPlatformMixin, WithInternalIsolateMixin, WithIsolateMixin_TestWithPlatform,
    WithIsolateScopeMixin,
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
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayBuilderTest {
    pub base: TestWithIsolateAndZone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayBuilderTest_vtable {
    pub destroy: unsafe fn(*mut BytecodeArrayBuilderTest),
    pub delete: unsafe fn(*mut BytecodeArrayBuilderTest),
    pub SetUp: unsafe fn(*mut BytecodeArrayBuilderTest),
    pub TearDown: unsafe fn(*mut BytecodeArrayBuilderTest),
    pub TestBody: unsafe fn(*mut BytecodeArrayBuilderTest),
    pub Setup: unsafe fn(*mut BytecodeArrayBuilderTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeArrayBuilderTest_VTABLE: rt::Const<(rt::VTable<BytecodeArrayBuilderTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BytecodeArrayBuilderTest_vtable {
            destroy: BytecodeArrayBuilderTest::dtor,
            delete: |p0| unsafe {
                BytecodeArrayBuilderTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl BytecodeArrayBuilderTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithIsolateAndZone::internal_ctor_19131(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) = &raw const BytecodeArrayBuilderTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithIsolateAndZone::internal_dtor_8de5d(this as *mut TestWithIsolateAndZone);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayBuilderTest_AllBytecodesGenerated_Test {
    pub base: BytecodeArrayBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayBuilderTest_AllBytecodesGenerated_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeArrayBuilderTest_AllBytecodesGenerated_Test),
    pub delete: unsafe fn(*mut BytecodeArrayBuilderTest_AllBytecodesGenerated_Test),
    pub SetUp: unsafe fn(*mut BytecodeArrayBuilderTest_AllBytecodesGenerated_Test),
    pub TearDown: unsafe fn(*mut BytecodeArrayBuilderTest_AllBytecodesGenerated_Test),
    pub TestBody: unsafe fn(*mut BytecodeArrayBuilderTest_AllBytecodesGenerated_Test),
    pub Setup:
        unsafe fn(*mut BytecodeArrayBuilderTest_AllBytecodesGenerated_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeArrayBuilderTest_AllBytecodesGenerated_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeArrayBuilderTest_AllBytecodesGenerated_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeArrayBuilderTest_AllBytecodesGenerated_Test_vtable {
        destroy: BytecodeArrayBuilderTest_AllBytecodesGenerated_Test::dtor,
        delete: |p0| unsafe {
            BytecodeArrayBuilderTest_AllBytecodesGenerated_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BytecodeArrayBuilderTest_AllBytecodesGenerated_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BytecodeArrayBuilderTest_AllBytecodesGenerated_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BytecodeArrayBuilderTest::ctor(this as *mut BytecodeArrayBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const BytecodeArrayBuilderTest_AllBytecodesGenerated_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(script_context_cells, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            script_context_cells,
            &raw mut (*v8_flags.p()).script_context_cells,
            true,
        );
        let _script_context_cells = rt::guard(script_context_cells);
        rt::local!(function_context_cells, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            function_context_cells,
            &raw mut (*v8_flags.p()).function_context_cells,
            true,
        );
        let _function_context_cells = rt::guard(function_context_cells);
        rt::local!(feedback_spec, FeedbackVectorSpec);
        FeedbackVectorSpec::ctor(feedback_spec, TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone));
        rt::local!(builder, BytecodeArrayBuilder);
        BytecodeArrayBuilder::ctor(
            builder,
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            1,
            131,
            feedback_spec,
            SourcePositionTableBuilder::RECORD_SOURCE_POSITIONS,
        );
        let _builder = rt::guard(builder);
        let factory = Isolate::factory(WithInternalIsolateMixin::<
            WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        >::isolate::<WithDefaultPlatformMixin<Test>, 0>(
            this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        ));
        rt::local!(ast_factory, AstValueFactory);
        AstValueFactory::ctor(
            ast_factory,
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            Isolate::ast_string_constants(WithInternalIsolateMixin::<
                WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            >::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
            )),
            HashSeed::new_Isolate_ptr(WithInternalIsolateMixin::<
                WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            >::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
            )),
        );
        let _ast_factory = rt::guard(ast_factory);
        rt::local!(scope, DeclarationScope);
        DeclarationScope::ctor(
            scope,
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            ast_factory,
            repl_mode::kNo,
        );
        let scope_info = FactoryBase::<Factory>::internal_NewScopeInfo_i32_AllocationType_d0bfc(
            factory as *mut FactoryBase<Factory>,
            0,
            allocation_type::kOld,
        );
        let flags = ScopeInfo_Flags::new().with_has_context_cells(true);
        ScopeInfo::set_flags(scope_info.internal_op_arrow_const_e867b().op_arrow(), flags, kRelaxedStore);
        ScopeInfo::set_context_local_count(scope_info.internal_op_arrow_const_e867b().op_arrow(), 0);
        ScopeInfo::set_parameter_count(scope_info.internal_op_arrow_const_e867b().op_arrow(), 0);
        ScopeInfo::set_position_info_start(scope_info.internal_op_arrow_const_e867b().op_arrow(), 0);
        ScopeInfo::set_position_info_end(scope_info.internal_op_arrow_const_e867b().op_arrow(), 0);
        DeclarationScope::SetScriptScopeInfo(scope, scope_info);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(BytecodeArrayBuilder::locals_count(builder), 131);
        rt::check!(_cmp, V8_Fatal, c"builder.locals_count() == 131");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(BytecodeArrayBuilder::fixed_register_count(builder), 131);
        rt::check!(_cmp, V8_Fatal, c"builder.fixed_register_count() == 131");
        let reg = Register::new(0);
        let other = Register::new(reg.index().wrapping_add(1));
        let wide = Register::new(128);
        let empty = RegisterList::new();
        let single = BytecodeUtils::NewRegisterList(0, 1);
        let pair = BytecodeUtils::NewRegisterList(0, 2);
        let triple = BytecodeUtils::NewRegisterList(0, 3);
        let reg_list = BytecodeUtils::NewRegisterList(0, 10);
        // Emit argument creation operations.
        BytecodeArrayBuilder::CreateArguments(
            BytecodeArrayBuilder::CreateArguments(
                BytecodeArrayBuilder::CreateArguments(builder, create_arguments_type::kMappedArguments),
                create_arguments_type::kUnmappedArguments,
            ),
            create_arguments_type::kRestParameter,
        );
        // Emit constant loads.
        BytecodeArrayBuilder::StoreAccumulatorInRegister(
            BytecodeArrayBuilder::LoadFalse(BytecodeArrayBuilder::StoreAccumulatorInRegister(
                BytecodeArrayBuilder::LoadTrue(BytecodeArrayBuilder::StoreAccumulatorInRegister(
                    BytecodeArrayBuilder::LoadTdzHole(BytecodeArrayBuilder::StoreAccumulatorInRegister(
                        BytecodeArrayBuilder::LoadTheHole(BytecodeArrayBuilder::StoreAccumulatorInRegister(
                            BytecodeArrayBuilder::LoadNull(BytecodeArrayBuilder::StoreAccumulatorInRegister(
                                BytecodeArrayBuilder::LoadUndefined(BytecodeArrayBuilder::StoreAccumulatorInRegister(
                                    BytecodeArrayBuilder::LoadLiteral_AstRawString_ptr(
                                        BytecodeArrayBuilder::StoreAccumulatorInRegister(
                                            BytecodeArrayBuilder::LoadLiteral_Tagged_Smi(
                                                BytecodeArrayBuilder::StoreAccumulatorInRegister(
                                                    BytecodeArrayBuilder::CompareOperation(
                                                        BytecodeArrayBuilder::LoadLiteral_Tagged_Smi(
                                                            BytecodeArrayBuilder::StoreAccumulatorInRegister(
                                                                BytecodeArrayBuilder::LoadLiteral_Tagged_Smi(
                                                                    builder,
                                                                    Smi::zero(),
                                                                ),
                                                                reg,
                                                            ),
                                                            Smi::FromInt(8),
                                                        ),
                                                        Token::kEq,
                                                        reg,
                                                        kFeedbackIsEmbedded,
                                                    ),
                                                    reg,
                                                ),
                                                Smi::FromInt(10000000),
                                            ),
                                            reg,
                                        ),
                                        AstValueFactory::GetOneByteString(ast_factory, c"A constant".as_ptr()),
                                    ),
                                    reg,
                                )),
                                reg,
                            )),
                            reg,
                        )),
                        reg,
                    )),
                    reg,
                )),
                reg,
            )),
            wide,
        );
        // Emit Ldar and Star taking care to foil the register optimizer.
        BytecodeArrayBuilder::LoadNull(BytecodeArrayBuilder::StoreAccumulatorInRegister(
            BytecodeArrayBuilder::BinaryOperation(
                BytecodeArrayBuilder::LoadAccumulatorWithRegister(builder, other),
                Token::kAdd,
                reg,
                kFeedbackIsEmbedded,
            ),
            reg,
        ));
        // The above had a lot of Star0, but we must also emit the rest of
        // the short-star codes.
        for i in 1..16i32 {
            BytecodeArrayBuilder::StoreAccumulatorInRegister(builder, Register::new(i));
        }
        // Emit register-register transfer.
        BytecodeArrayBuilder::MoveRegister(builder, reg, other);
        BytecodeArrayBuilder::MoveRegister(builder, reg, wide);
        let load_global_slot = FeedbackVectorSpec::AddLoadGlobalICSlot(feedback_spec, typeof_mode::kNotInside);
        let load_global_typeof_slot = FeedbackVectorSpec::AddLoadGlobalICSlot(feedback_spec, typeof_mode::kInside);
        let sloppy_store_global_slot = FeedbackVectorSpec::AddStoreGlobalICSlot(feedback_spec, language_mode::kSloppy);
        let load_slot = FeedbackVectorSpec::AddLoadICSlot(feedback_spec);
        let call_slot = FeedbackVectorSpec::AddCallICSlot(feedback_spec);
        let keyed_load_slot = FeedbackVectorSpec::AddKeyedLoadICSlot(feedback_spec);
        let sloppy_store_slot = FeedbackVectorSpec::AddStoreICSlot(feedback_spec, language_mode::kSloppy);
        let strict_store_slot = FeedbackVectorSpec::AddStoreICSlot(feedback_spec, language_mode::kStrict);
        let sloppy_keyed_store_slot = FeedbackVectorSpec::AddKeyedStoreICSlot(feedback_spec, language_mode::kSloppy);
        let strict_keyed_store_slot = FeedbackVectorSpec::AddKeyedStoreICSlot(feedback_spec, language_mode::kStrict);
        let define_named_own_slot = FeedbackVectorSpec::AddDefineNamedOwnICSlot(feedback_spec);
        let store_array_element_slot = FeedbackVectorSpec::AddStoreInArrayLiteralICSlot(feedback_spec);
        // Emit global load / store operations.
        let name = AstValueFactory::GetOneByteString(ast_factory, c"var_name".as_ptr());
        BytecodeArrayBuilder::StoreGlobal(
            BytecodeArrayBuilder::LoadGlobal(
                BytecodeArrayBuilder::LoadGlobal(builder, name, load_global_slot.ToInt(), typeof_mode::kNotInside),
                name,
                load_global_typeof_slot.ToInt(),
                typeof_mode::kInside,
            ),
            name,
            sloppy_store_global_slot.ToInt(),
        );
        // Emit context operations.
        let mut var1 = Variable::new(
            scope as *mut Scope,
            name,
            variable_mode::kLet,
            NORMAL_VARIABLE,
            kCreatedInitialized,
            kNotAssigned,
            is_static_flag::kNotStatic,
        );
        Variable::AllocateTo(&raw mut var1, CONTEXT, 1);
        Variable::SetMaybeAssigned(&raw mut var1);
        let mut var2 = Variable::new(
            scope as *mut Scope,
            name,
            variable_mode::kLet,
            NORMAL_VARIABLE,
            kCreatedInitialized,
            kNotAssigned,
            is_static_flag::kNotStatic,
        );
        Variable::AllocateTo(&raw mut var2, CONTEXT, 1);
        let mut var3 = Variable::new(
            scope as *mut Scope,
            name,
            variable_mode::kLet,
            NORMAL_VARIABLE,
            kCreatedInitialized,
            kNotAssigned,
            is_static_flag::kNotStatic,
        );
        Variable::AllocateTo(&raw mut var3, CONTEXT, 3);
        // Emit context operations which operate on the script context.
        BytecodeArrayBuilder::StoreContextSlot(
            BytecodeArrayBuilder::LoadContextSlot(
                BytecodeArrayBuilder::StoreContextSlot(
                    BytecodeArrayBuilder::LoadContextSlot(
                        BytecodeArrayBuilder::PopContext(BytecodeArrayBuilder::PushContext(builder, reg), reg),
                        reg,
                        &raw mut var1,
                        0,
                    ),
                    reg,
                    &raw mut var1,
                    0,
                ),
                reg,
                &raw mut var2,
                0,
            ),
            reg,
            &raw mut var3,
            0,
        );
        // Emit context operations which operate on the local context.
        BytecodeArrayBuilder::LoadContextSlot(
            BytecodeArrayBuilder::StoreContextSlot(
                BytecodeArrayBuilder::LoadContextSlot(
                    BytecodeArrayBuilder::StoreContextSlot(
                        BytecodeArrayBuilder::LoadContextSlot(builder, Register::current_context(), &raw mut var1, 0),
                        Register::current_context(),
                        &raw mut var1,
                        0,
                    ),
                    Register::current_context(),
                    &raw mut var2,
                    0,
                ),
                Register::current_context(),
                &raw mut var3,
                0,
            ),
            Register::current_context(),
            &raw mut var1,
            0,
        );
        // Emit context operations.
        rt::local!(fun_scope, DeclarationScope);
        DeclarationScope::ctor_ScopeType(
            fun_scope,
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            FUNCTION_SCOPE,
            ast_factory,
            scope_info,
        );
        let mut fun_var1 = Variable::new(
            fun_scope as *mut Scope,
            name,
            variable_mode::kVar,
            NORMAL_VARIABLE,
            kCreatedInitialized,
            kNotAssigned,
            is_static_flag::kNotStatic,
        );
        Variable::AllocateTo(&raw mut fun_var1, CONTEXT, 1);
        Variable::SetMaybeAssigned(&raw mut fun_var1);
        let mut fun_var2 = Variable::new(
            fun_scope as *mut Scope,
            name,
            variable_mode::kVar,
            NORMAL_VARIABLE,
            kCreatedInitialized,
            kNotAssigned,
            is_static_flag::kNotStatic,
        );
        Variable::AllocateTo(&raw mut fun_var2, CONTEXT, 1);
        let mut fun_var3 = Variable::new(
            fun_scope as *mut Scope,
            name,
            variable_mode::kVar,
            NORMAL_VARIABLE,
            kCreatedInitialized,
            kNotAssigned,
            is_static_flag::kNotStatic,
        );
        Variable::AllocateTo(&raw mut fun_var3, CONTEXT, 3);
        BytecodeArrayBuilder::PopContext(
            BytecodeArrayBuilder::StoreContextSlot(
                BytecodeArrayBuilder::LoadContextSlot(
                    BytecodeArrayBuilder::StoreContextSlot(
                        BytecodeArrayBuilder::LoadContextSlot(
                            BytecodeArrayBuilder::PushContext(
                                BytecodeArrayBuilder::StoreContextSlot(
                                    BytecodeArrayBuilder::LoadContextSlot(
                                        BytecodeArrayBuilder::StoreContextSlot(
                                            BytecodeArrayBuilder::LoadContextSlot(
                                                BytecodeArrayBuilder::StoreAccumulatorInRegister(
                                                    BytecodeArrayBuilder::CreateFunctionContext(
                                                        builder,
                                                        fun_scope as *const Scope,
                                                        3,
                                                    ),
                                                    reg,
                                                ),
                                                reg,
                                                &raw mut fun_var1,
                                                0,
                                            ),
                                            reg,
                                            &raw mut fun_var1,
                                            0,
                                        ),
                                        reg,
                                        &raw mut fun_var2,
                                        0,
                                    ),
                                    reg,
                                    &raw mut fun_var3,
                                    0,
                                ),
                                reg,
                            ),
                            Register::current_context(),
                            &raw mut fun_var1,
                            0,
                        ),
                        Register::current_context(),
                        &raw mut fun_var1,
                        0,
                    ),
                    Register::current_context(),
                    &raw mut fun_var2,
                    0,
                ),
                Register::current_context(),
                &raw mut fun_var3,
                0,
            ),
            reg,
        );
        let scope_info2 = FactoryBase::<Factory>::internal_NewScopeInfo_i32_AllocationType_d0bfc(
            factory as *mut FactoryBase<Factory>,
            0,
            allocation_type::kOld,
        );
        let flags2 = ScopeInfo_Flags::new().with_has_context_cells(false);
        ScopeInfo::set_flags(scope_info2.internal_op_arrow_const_e867b().op_arrow(), flags2, kRelaxedStore);
        ScopeInfo::set_context_local_count(scope_info2.internal_op_arrow_const_e867b().op_arrow(), 0);
        ScopeInfo::set_parameter_count(scope_info2.internal_op_arrow_const_e867b().op_arrow(), 0);
        ScopeInfo::set_position_info_start(scope_info2.internal_op_arrow_const_e867b().op_arrow(), 0);
        ScopeInfo::set_position_info_end(scope_info2.internal_op_arrow_const_e867b().op_arrow(), 0);
        rt::local!(fun_scope2, DeclarationScope);
        DeclarationScope::ctor_ScopeType(
            fun_scope2,
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            FUNCTION_SCOPE,
            ast_factory,
            scope_info2,
        );
        DeclarationScope::SetHasNonSimpleParameters(fun_scope2);
        let mut fun2_var1 = Variable::new(
            fun_scope2 as *mut Scope,
            name,
            variable_mode::kVar,
            NORMAL_VARIABLE,
            kCreatedInitialized,
            kNotAssigned,
            is_static_flag::kNotStatic,
        );
        Variable::AllocateTo(&raw mut fun2_var1, CONTEXT, 1);
        Variable::SetMaybeAssigned(&raw mut fun2_var1);
        BytecodeArrayBuilder::PopContext(
            BytecodeArrayBuilder::LoadContextSlot(
                BytecodeArrayBuilder::PushContext(
                    BytecodeArrayBuilder::LoadContextSlot(
                        BytecodeArrayBuilder::StoreAccumulatorInRegister(
                            BytecodeArrayBuilder::CreateFunctionContext(builder, fun_scope2 as *const Scope, 1),
                            reg,
                        ),
                        reg,
                        &raw mut fun2_var1,
                        0,
                    ),
                    reg,
                ),
                Register::current_context(),
                &raw mut fun2_var1,
                0,
            ),
            reg,
        );
        let scope_info3 = FactoryBase::<Factory>::internal_NewScopeInfo_i32_AllocationType_d0bfc(
            factory as *mut FactoryBase<Factory>,
            0,
            allocation_type::kOld,
        );
        let flags3 = ScopeInfo_Flags::new().with_is_hoisted_in_context(true);
        ScopeInfo::set_flags(scope_info3.internal_op_arrow_const_e867b().op_arrow(), flags3, kRelaxedStore);
        ScopeInfo::set_context_local_count(scope_info3.internal_op_arrow_const_e867b().op_arrow(), 0);
        ScopeInfo::set_parameter_count(scope_info3.internal_op_arrow_const_e867b().op_arrow(), 0);
        ScopeInfo::set_position_info_start(scope_info3.internal_op_arrow_const_e867b().op_arrow(), 0);
        ScopeInfo::set_position_info_end(scope_info3.internal_op_arrow_const_e867b().op_arrow(), 0);
        rt::local!(fun_scope3, DeclarationScope);
        DeclarationScope::ctor_ScopeType(
            fun_scope3,
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            FUNCTION_SCOPE,
            ast_factory,
            scope_info3,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Scope::is_hoisted_in_context(fun_scope3 as *const Scope)),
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
                            __data_: c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            __size_: 67,
                            _of: std::marker::PhantomData,
                        },
                        228,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"fun_scope3.is_hoisted_in_context()".as_ptr(),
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
        let flags4 = ScopeInfo_Flags::new().with_is_hoisted_in_context(false);
        ScopeInfo::set_flags(scope_info3.internal_op_arrow_const_e867b().op_arrow(), flags4, kRelaxedStore);
        rt::local!(fun_scope4, DeclarationScope);
        DeclarationScope::ctor_ScopeType(
            fun_scope4,
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            FUNCTION_SCOPE,
            ast_factory,
            scope_info3,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Scope::is_hoisted_in_context(fun_scope4 as *const Scope)),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            __size_: 67,
                            _of: std::marker::PhantomData,
                        },
                        234,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"fun_scope4.is_hoisted_in_context()".as_ptr(),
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
        // Emit load / store property operations.
        BytecodeArrayBuilder::SetPrivateField(
            BytecodeArrayBuilder::GetPrivateField(
                BytecodeArrayBuilder::StoreInArrayLiteral(
                    BytecodeArrayBuilder::DefineKeyedOwnProperty(
                        BytecodeArrayBuilder::DefineNamedOwnPropertyInLiteral(
                            BytecodeArrayBuilder::DefineNamedOwnProperty(
                                BytecodeArrayBuilder::SetKeyedProperty(
                                    BytecodeArrayBuilder::SetNamedProperty_AstRawString_ptr(
                                        BytecodeArrayBuilder::SetKeyedProperty(
                                            BytecodeArrayBuilder::SetNamedProperty_AstRawString_ptr(
                                                BytecodeArrayBuilder::LoadEnumeratedKeyedProperty(
                                                    BytecodeArrayBuilder::LoadKeyedProperty(
                                                        BytecodeArrayBuilder::LoadNamedPropertyFromSuper(
                                                            BytecodeArrayBuilder::LoadNamedProperty(
                                                                builder,
                                                                reg,
                                                                name,
                                                                load_slot.ToInt(),
                                                            ),
                                                            reg,
                                                            name,
                                                            load_slot.ToInt(),
                                                        ),
                                                        reg,
                                                        keyed_load_slot.ToInt(),
                                                    ),
                                                    reg,
                                                    reg,
                                                    reg,
                                                    keyed_load_slot.ToInt(),
                                                ),
                                                reg,
                                                name,
                                                sloppy_store_slot.ToInt(),
                                                language_mode::kSloppy,
                                            ),
                                            reg,
                                            reg,
                                            sloppy_keyed_store_slot.ToInt(),
                                            language_mode::kSloppy,
                                        ),
                                        reg,
                                        name,
                                        strict_store_slot.ToInt(),
                                        language_mode::kStrict,
                                    ),
                                    reg,
                                    reg,
                                    strict_keyed_store_slot.ToInt(),
                                    language_mode::kStrict,
                                ),
                                reg,
                                name,
                                define_named_own_slot.ToInt(),
                            ),
                            reg,
                            name,
                            define_named_own_slot.ToInt(),
                        ),
                        reg,
                        reg,
                        Flags::<i32, i32>::base_new_T_a7beb(define_keyed_own_property_flag::kNoFlags),
                        define_named_own_slot.ToInt(),
                    ),
                    reg,
                    reg,
                    store_array_element_slot.ToInt(),
                ),
                reg,
                0,
                0,
                reg,
                0,
            ),
            reg,
            0,
            0,
            reg,
            0,
        );
        // Emit Iterator-protocol operations
        BytecodeArrayBuilder::GetIterator(builder, reg, load_slot.ToInt(), call_slot.ToInt());
        BytecodeArrayBuilder::ForOfNext(builder, reg, reg, 1);
        BytecodeArrayBuilder::ArrayDestructure(builder, pair, 2);
        // Emit load / store lookup slots.
        BytecodeArrayBuilder::StoreLookupSlot(
            BytecodeArrayBuilder::StoreLookupSlot(
                BytecodeArrayBuilder::StoreLookupSlot(
                    BytecodeArrayBuilder::LoadLookupSlot(
                        BytecodeArrayBuilder::LoadLookupSlot(builder, name, typeof_mode::kNotInside),
                        name,
                        typeof_mode::kInside,
                    ),
                    name,
                    language_mode::kSloppy,
                    lookup_hoisting_mode::kNormal,
                ),
                name,
                language_mode::kSloppy,
                lookup_hoisting_mode::kLegacySloppy,
            ),
            name,
            language_mode::kStrict,
            lookup_hoisting_mode::kNormal,
        );
        // Emit load / store lookup slots with context fast paths.
        BytecodeArrayBuilder::LoadLookupContextSlot(
            BytecodeArrayBuilder::LoadLookupContextSlot(
                BytecodeArrayBuilder::LoadLookupContextSlot(
                    BytecodeArrayBuilder::LoadLookupContextSlot(
                        builder,
                        name,
                        typeof_mode::kNotInside,
                        context_mode::kNoContextCells,
                        1,
                        0,
                    ),
                    name,
                    typeof_mode::kInside,
                    context_mode::kNoContextCells,
                    1,
                    0,
                ),
                name,
                typeof_mode::kNotInside,
                context_mode::kHasContextCells,
                1,
                0,
            ),
            name,
            typeof_mode::kInside,
            context_mode::kHasContextCells,
            1,
            0,
        );
        // Emit load / store lookup slots with global fast paths.
        BytecodeArrayBuilder::LoadLookupGlobalSlot(
            BytecodeArrayBuilder::LoadLookupGlobalSlot(builder, name, typeof_mode::kNotInside, 1, 0),
            name,
            typeof_mode::kInside,
            1,
            0,
        );
        // Emit closure operations.
        BytecodeArrayBuilder::CreateClosure(builder, 0, 1, CreateClosureFlags::Encode(false) as i32);
        // Emit create context operation.
        BytecodeArrayBuilder::CreateBlockContext(builder, scope as *const Scope);
        BytecodeArrayBuilder::CreateCatchContext(builder, reg, scope as *const Scope);
        BytecodeArrayBuilder::CreateFunctionContext(builder, scope as *const Scope, 1);
        BytecodeArrayBuilder::CreateEvalContext(builder, scope as *const Scope, 1);
        BytecodeArrayBuilder::CreateWithContext(builder, reg, scope as *const Scope);
        // Emit literal creation operations.
        BytecodeArrayBuilder::CreateRegExpLiteral(
            builder,
            AstValueFactory::GetOneByteString(ast_factory, c"a".as_ptr()),
            0,
            0,
        );
        BytecodeArrayBuilder::CreateArrayLiteral(builder, 0, 0, 0);
        BytecodeArrayBuilder::CreateObjectLiteral(builder, 0, 0, 0);
        // Emit tagged template operations.
        BytecodeArrayBuilder::GetTemplateObject(builder, 0, 0);
        // Call operations.
        BytecodeArrayBuilder::CallWithSpread(
            BytecodeArrayBuilder::CallJSRuntime(
                BytecodeArrayBuilder::CallRuntimeForPair_RegisterList(
                    BytecodeArrayBuilder::CallRuntime_Register(
                        BytecodeArrayBuilder::CallUndefinedReceiver(
                            BytecodeArrayBuilder::CallUndefinedReceiver(
                                BytecodeArrayBuilder::CallUndefinedReceiver(
                                    BytecodeArrayBuilder::CallUndefinedReceiver(
                                        BytecodeArrayBuilder::CallProperty(
                                            BytecodeArrayBuilder::CallProperty(
                                                BytecodeArrayBuilder::CallProperty(
                                                    BytecodeArrayBuilder::CallProperty(
                                                        BytecodeArrayBuilder::CallAnyReceiver(
                                                            builder, reg, reg_list, 1,
                                                        ),
                                                        reg,
                                                        reg_list,
                                                        1,
                                                    ),
                                                    reg,
                                                    single,
                                                    1,
                                                ),
                                                reg,
                                                pair,
                                                1,
                                            ),
                                            reg,
                                            triple,
                                            1,
                                        ),
                                        reg,
                                        reg_list,
                                        1,
                                    ),
                                    reg,
                                    empty,
                                    1,
                                ),
                                reg,
                                single,
                                1,
                            ),
                            reg,
                            pair,
                            1,
                        ),
                        Runtime::kIsArray,
                        reg,
                    ),
                    Runtime::kLoadLookupSlotForCall,
                    reg_list,
                    pair,
                ),
                Context::PROMISE_THEN_INDEX as i32,
                reg_list,
            ),
            reg,
            reg_list,
            1,
        );
        // Emit binary operator invocations.
        BytecodeArrayBuilder::BinaryOperation(
            BytecodeArrayBuilder::BinaryOperation(
                BytecodeArrayBuilder::BinaryOperation(
                    BytecodeArrayBuilder::BinaryOperation(
                        BytecodeArrayBuilder::BinaryOperation(
                            BytecodeArrayBuilder::BinaryOperation(builder, Token::kAdd, reg, kFeedbackIsEmbedded),
                            Token::kSub,
                            reg,
                            kFeedbackIsEmbedded,
                        ),
                        Token::kMul,
                        reg,
                        kFeedbackIsEmbedded,
                    ),
                    Token::kDiv,
                    reg,
                    kFeedbackIsEmbedded,
                ),
                Token::kMod,
                reg,
                kFeedbackIsEmbedded,
            ),
            Token::kExp,
            reg,
            kFeedbackIsEmbedded,
        );
        BytecodeArrayBuilder::Add_StringConstant_Internalize(
            builder,
            Token::kAdd,
            reg,
            1,
            add_string_constant_and_internalize_variant::kLhsIsStringConstant,
        );
        // Emit bitwise operator invocations
        BytecodeArrayBuilder::BinaryOperation(
            BytecodeArrayBuilder::BinaryOperation(
                BytecodeArrayBuilder::BinaryOperation(builder, Token::kBitOr, reg, kFeedbackIsEmbedded),
                Token::kBitXor,
                reg,
                kFeedbackIsEmbedded,
            ),
            Token::kBitAnd,
            reg,
            kFeedbackIsEmbedded,
        );
        // Emit shift operator invocations
        BytecodeArrayBuilder::BinaryOperation(
            BytecodeArrayBuilder::BinaryOperation(
                BytecodeArrayBuilder::BinaryOperation(builder, Token::kShl, reg, kFeedbackIsEmbedded),
                Token::kSar,
                reg,
                kFeedbackIsEmbedded,
            ),
            Token::kShr,
            reg,
            kFeedbackIsEmbedded,
        );
        // Emit Smi binary operations.
        BytecodeArrayBuilder::BinaryOperationSmiLiteral(
            BytecodeArrayBuilder::BinaryOperationSmiLiteral(
                BytecodeArrayBuilder::BinaryOperationSmiLiteral(
                    BytecodeArrayBuilder::BinaryOperationSmiLiteral(
                        BytecodeArrayBuilder::BinaryOperationSmiLiteral(
                            BytecodeArrayBuilder::BinaryOperationSmiLiteral(
                                BytecodeArrayBuilder::BinaryOperationSmiLiteral(
                                    BytecodeArrayBuilder::BinaryOperationSmiLiteral(
                                        BytecodeArrayBuilder::BinaryOperationSmiLiteral(
                                            BytecodeArrayBuilder::BinaryOperationSmiLiteral(
                                                BytecodeArrayBuilder::BinaryOperationSmiLiteral(
                                                    BytecodeArrayBuilder::BinaryOperationSmiLiteral(
                                                        builder,
                                                        Token::kAdd,
                                                        Smi::FromInt(42),
                                                        kFeedbackIsEmbedded,
                                                    ),
                                                    Token::kSub,
                                                    Smi::FromInt(42),
                                                    kFeedbackIsEmbedded,
                                                ),
                                                Token::kMul,
                                                Smi::FromInt(42),
                                                kFeedbackIsEmbedded,
                                            ),
                                            Token::kDiv,
                                            Smi::FromInt(42),
                                            kFeedbackIsEmbedded,
                                        ),
                                        Token::kMod,
                                        Smi::FromInt(42),
                                        kFeedbackIsEmbedded,
                                    ),
                                    Token::kExp,
                                    Smi::FromInt(42),
                                    kFeedbackIsEmbedded,
                                ),
                                Token::kBitOr,
                                Smi::FromInt(42),
                                kFeedbackIsEmbedded,
                            ),
                            Token::kBitXor,
                            Smi::FromInt(42),
                            kFeedbackIsEmbedded,
                        ),
                        Token::kBitAnd,
                        Smi::FromInt(42),
                        kFeedbackIsEmbedded,
                    ),
                    Token::kShl,
                    Smi::FromInt(42),
                    kFeedbackIsEmbedded,
                ),
                Token::kSar,
                Smi::FromInt(42),
                kFeedbackIsEmbedded,
            ),
            Token::kShr,
            Smi::FromInt(42),
            kFeedbackIsEmbedded,
        );
        // Emit unary and count operator invocations.
        BytecodeArrayBuilder::UnaryOperation(
            BytecodeArrayBuilder::UnaryOperation(
                BytecodeArrayBuilder::UnaryOperation(
                    BytecodeArrayBuilder::UnaryOperation(
                        BytecodeArrayBuilder::UnaryOperation(builder, Token::kInc, kFeedbackIsEmbedded),
                        Token::kDec,
                        kFeedbackIsEmbedded,
                    ),
                    Token::kAdd,
                    1,
                ),
                Token::kSub,
                kFeedbackIsEmbedded,
            ),
            Token::kBitNot,
            kFeedbackIsEmbedded,
        );
        // Emit unary operator invocations.
        BytecodeArrayBuilder::TypeOf(
            BytecodeArrayBuilder::LogicalNot(
                BytecodeArrayBuilder::LogicalNot(builder, bytecode_array_builder_to_boolean_mode::kConvertToBoolean),
                bytecode_array_builder_to_boolean_mode::kAlreadyBoolean,
            ),
            1,
        );
        // Emit delete
        BytecodeArrayBuilder::Delete(
            BytecodeArrayBuilder::Delete(builder, reg, language_mode::kSloppy),
            reg,
            language_mode::kStrict,
        );
        // Emit construct.
        BytecodeArrayBuilder::ConstructForwardAllArgs(
            BytecodeArrayBuilder::ConstructWithSpread(
                BytecodeArrayBuilder::Construct(builder, reg, reg_list, 1),
                reg,
                reg_list,
                1,
            ),
            reg,
            1,
        );
        // Emit test operator invocations.
        BytecodeArrayBuilder::CompareNull(BytecodeArrayBuilder::CompareUndefined(
            BytecodeArrayBuilder::CompareUndetectable(BytecodeArrayBuilder::CompareReference(
                BytecodeArrayBuilder::CompareOperation(
                    BytecodeArrayBuilder::CompareOperation(
                        BytecodeArrayBuilder::CompareTypeOf(
                            BytecodeArrayBuilder::CompareOperation(
                                BytecodeArrayBuilder::CompareOperation(
                                    BytecodeArrayBuilder::CompareOperation(
                                        BytecodeArrayBuilder::CompareOperation(
                                            BytecodeArrayBuilder::CompareOperation(
                                                BytecodeArrayBuilder::CompareOperation(
                                                    builder,
                                                    Token::kEq,
                                                    reg,
                                                    kFeedbackIsEmbedded,
                                                ),
                                                Token::kEqStrict,
                                                reg,
                                                kFeedbackIsEmbedded,
                                            ),
                                            Token::kLessThan,
                                            reg,
                                            kFeedbackIsEmbedded,
                                        ),
                                        Token::kGreaterThan,
                                        reg,
                                        kFeedbackIsEmbedded,
                                    ),
                                    Token::kLessThanEq,
                                    reg,
                                    kFeedbackIsEmbedded,
                                ),
                                Token::kGreaterThanEq,
                                reg,
                                kFeedbackIsEmbedded,
                            ),
                            test_type_of_flags_literal_flag::kNumber,
                        ),
                        Token::kInstanceOf,
                        reg,
                        2,
                    ),
                    Token::kIn,
                    reg,
                    3,
                ),
                reg,
            )),
        ));
        // Emit conversion operator invocations.
        BytecodeArrayBuilder::ToBoolean(
            BytecodeArrayBuilder::ToString(BytecodeArrayBuilder::ToName(BytecodeArrayBuilder::ToObject(
                BytecodeArrayBuilder::ToNumeric(BytecodeArrayBuilder::ToNumber(builder, 1), 1),
                reg,
            ))),
            bytecode_array_builder_to_boolean_mode::kConvertToBoolean,
        );
        // Emit GetSuperConstructor.
        BytecodeArrayBuilder::GetSuperConstructor(builder, reg);
        // Constructor check for GetSuperConstructor.
        BytecodeArrayBuilder::ThrowIfNotSuperConstructor(builder, reg);
        // Hole checks.
        BytecodeArrayBuilder::ThrowSuperNotCalledIfTdzHole(BytecodeArrayBuilder::ThrowSuperAlreadyCalledIfNotTdzHole(
            BytecodeArrayBuilder::ThrowReferenceErrorIfTdzHole(builder, name),
        ));
        // Short jumps with Imm8 operands
        let mut loop_header = BytecodeLoopHeader::new();
        let mut after_jump1 = BytecodeLabel::new();
        let mut after_jump2 = BytecodeLabel::new();
        let mut after_jump3 = BytecodeLabel::new();
        let mut after_jump4 = BytecodeLabel::new();
        let mut after_jump5 = BytecodeLabel::new();
        let mut after_jump6 = BytecodeLabel::new();
        let mut after_jump7 = BytecodeLabel::new();
        let mut after_jump8 = BytecodeLabel::new();
        let mut after_jump9 = BytecodeLabel::new();
        let mut after_jump10 = BytecodeLabel::new();
        let mut after_jump11 = BytecodeLabel::new();
        let mut after_jump12 = BytecodeLabel::new();
        let mut after_loop = BytecodeLabel::new();
        BytecodeArrayBuilder::Bind(BytecodeArrayBuilder::JumpLoop(BytecodeArrayBuilder::Bind(BytecodeArrayBuilder::JumpIfFalse(BytecodeArrayBuilder::Bind(BytecodeArrayBuilder::JumpIfFalse(BytecodeArrayBuilder::Bind(BytecodeArrayBuilder::JumpIfTrue(BytecodeArrayBuilder::Bind(BytecodeArrayBuilder::JumpIfTrue(BytecodeArrayBuilder::Bind(BytecodeArrayBuilder::JumpIfForInDone(BytecodeArrayBuilder::Bind(BytecodeArrayBuilder::JumpIfJSReceiver(BytecodeArrayBuilder::Bind(BytecodeArrayBuilder::JumpIfUndefinedOrNull(BytecodeArrayBuilder::Bind(BytecodeArrayBuilder::JumpIfNotUndefined(BytecodeArrayBuilder::Bind(BytecodeArrayBuilder::JumpIfUndefined(BytecodeArrayBuilder::Bind(BytecodeArrayBuilder::JumpIfNotNull(BytecodeArrayBuilder::Bind(BytecodeArrayBuilder::JumpIfNull(BytecodeArrayBuilder::Bind(BytecodeArrayBuilder::Jump(BytecodeArrayBuilder::Bind_BytecodeLoopHeader_ptr(BytecodeArrayBuilder::JumpIfNull(builder, &raw mut after_loop), &raw mut loop_header), &raw mut after_jump1), &raw mut after_jump1), &raw mut after_jump2), &raw mut after_jump2), &raw mut after_jump3), &raw mut after_jump3), &raw mut after_jump4), &raw mut after_jump4), &raw mut after_jump5), &raw mut after_jump5), &raw mut after_jump6), &raw mut after_jump6), &raw mut after_jump7), &raw mut after_jump7), &raw mut after_jump8, reg, reg), &raw mut after_jump8), bytecode_array_builder_to_boolean_mode::kConvertToBoolean, &raw mut after_jump9), &raw mut after_jump9), bytecode_array_builder_to_boolean_mode::kAlreadyBoolean, &raw mut after_jump10), &raw mut after_jump10), bytecode_array_builder_to_boolean_mode::kConvertToBoolean, &raw mut after_jump11), &raw mut after_jump11), bytecode_array_builder_to_boolean_mode::kAlreadyBoolean, &raw mut after_jump12), &raw mut after_jump12), &raw mut loop_header, 0, 0, 0), &raw mut after_loop);
        let mut end: [BytecodeLabel; 12] = {
            rt::local!(v_9, [BytecodeLabel; 12]);
            rt::construct_array(v_9 as *mut BytecodeLabel, 12usize, |e_10| *e_10 = BytecodeLabel::new());
            *v_9
        };
        // Longer jumps with constant operands
        let mut after_jump = BytecodeLabel::new();
        BytecodeArrayBuilder::JumpIfForInDone(
            BytecodeArrayBuilder::JumpIfJSReceiver(
                BytecodeArrayBuilder::LoadLiteral_AstRawString_ptr(
                    BytecodeArrayBuilder::JumpIfUndefinedOrNull(
                        BytecodeArrayBuilder::JumpIfNotUndefined(
                            BytecodeArrayBuilder::JumpIfUndefined(
                                BytecodeArrayBuilder::JumpIfNotNull(
                                    BytecodeArrayBuilder::JumpIfNull(
                                        BytecodeArrayBuilder::JumpIfFalse(
                                            BytecodeArrayBuilder::JumpIfFalse(
                                                BytecodeArrayBuilder::JumpIfTrue(
                                                    BytecodeArrayBuilder::JumpIfTrue(
                                                        BytecodeArrayBuilder::Bind(
                                                            BytecodeArrayBuilder::Jump(
                                                                BytecodeArrayBuilder::JumpIfNull(
                                                                    builder,
                                                                    &raw mut after_jump,
                                                                ),
                                                                &raw mut end[0],
                                                            ),
                                                            &raw mut after_jump,
                                                        ),
                                                        bytecode_array_builder_to_boolean_mode::kConvertToBoolean,
                                                        &raw mut end[1],
                                                    ),
                                                    bytecode_array_builder_to_boolean_mode::kAlreadyBoolean,
                                                    &raw mut end[2],
                                                ),
                                                bytecode_array_builder_to_boolean_mode::kConvertToBoolean,
                                                &raw mut end[3],
                                            ),
                                            bytecode_array_builder_to_boolean_mode::kAlreadyBoolean,
                                            &raw mut end[4],
                                        ),
                                        &raw mut end[5],
                                    ),
                                    &raw mut end[6],
                                ),
                                &raw mut end[7],
                            ),
                            &raw mut end[8],
                        ),
                        &raw mut end[9],
                    ),
                    AstValueFactory::prototype_string(ast_factory),
                ),
                &raw mut end[10],
            ),
            &raw mut end[11],
            reg,
            reg,
        );
        // Emit Smi table switch bytecode.
        let jump_table = BytecodeArrayBuilder::AllocateJumpTable(builder, 1, 0);
        BytecodeArrayBuilder::Bind_BytecodeJumpTable_ptr(
            BytecodeArrayBuilder::SwitchOnSmiNoFeedback(builder, jump_table),
            jump_table,
            0,
        );
        // Emit set pending message bytecode.
        BytecodeArrayBuilder::SetPendingMessage(builder);
        // Emit throw and re-throw in it's own basic block so that the rest of the
        // code isn't omitted due to being dead.
        let mut after_throw = BytecodeLabel::new();
        let mut after_rethrow = BytecodeLabel::new();
        BytecodeArrayBuilder::Bind(
            BytecodeArrayBuilder::Throw(BytecodeArrayBuilder::JumpIfNull(builder, &raw mut after_throw)),
            &raw mut after_throw,
        );
        BytecodeArrayBuilder::Bind(
            BytecodeArrayBuilder::ReThrow(BytecodeArrayBuilder::JumpIfNull(builder, &raw mut after_rethrow)),
            &raw mut after_rethrow,
        );
        BytecodeArrayBuilder::ForInStep(
            BytecodeArrayBuilder::ForInNext(
                BytecodeArrayBuilder::ForInPrepare(BytecodeArrayBuilder::ForInEnumerate(builder, reg), triple, 1),
                reg,
                reg,
                pair,
                1,
            ),
            reg,
        );
        // Wide constant pool loads
        for i in 0..1024i32 {
            // Emit junk in constant pool to force wide constant pool index.
            BytecodeArrayBuilder::LoadLiteral(builder, 2.5321 + i as f64);
        }
        BytecodeArrayBuilder::LoadLiteral_Tagged_Smi(builder, Smi::FromInt(20000000));
        let wide_name = AstValueFactory::GetOneByteString(ast_factory, c"var_wide_name".as_ptr());
        BytecodeArrayBuilder::DefineKeyedOwnPropertyInLiteral(
            builder,
            reg,
            reg,
            Flags::<i32, i32>::base_new_T_a7beb(define_keyed_own_property_in_literal_flag::kNoFlags),
            0,
        );
        // Emit wide context operations.
        let mut var = Variable::new(
            scope as *mut Scope,
            name,
            variable_mode::kVar,
            NORMAL_VARIABLE,
            kCreatedInitialized,
            kNotAssigned,
            is_static_flag::kNotStatic,
        );
        Variable::AllocateTo(&raw mut var, CONTEXT, 1024);
        Variable::SetMaybeAssigned(&raw mut var);
        BytecodeArrayBuilder::StoreContextSlot(
            BytecodeArrayBuilder::LoadContextSlot(builder, reg, &raw mut var, 0),
            reg,
            &raw mut var,
            0,
        );
        // Emit wide load / store lookup slots.
        BytecodeArrayBuilder::StoreLookupSlot(
            BytecodeArrayBuilder::StoreLookupSlot(
                BytecodeArrayBuilder::StoreLookupSlot(
                    BytecodeArrayBuilder::LoadLookupSlot(
                        BytecodeArrayBuilder::LoadLookupSlot(builder, wide_name, typeof_mode::kNotInside),
                        wide_name,
                        typeof_mode::kInside,
                    ),
                    wide_name,
                    language_mode::kSloppy,
                    lookup_hoisting_mode::kNormal,
                ),
                wide_name,
                language_mode::kSloppy,
                lookup_hoisting_mode::kLegacySloppy,
            ),
            wide_name,
            language_mode::kStrict,
            lookup_hoisting_mode::kNormal,
        );
        // CreateClosureWide
        BytecodeArrayBuilder::CreateClosure(builder, 1000, 321, CreateClosureFlags::Encode(false) as i32);
        // Emit wide variant of literal creation operations.
        BytecodeArrayBuilder::CloneObject(
            BytecodeArrayBuilder::CreateEmptyObjectLiteral(BytecodeArrayBuilder::CreateObjectLiteral(
                BytecodeArrayBuilder::CreateArrayFromIterable(BytecodeArrayBuilder::CreateEmptyArrayLiteral(
                    BytecodeArrayBuilder::CreateArrayLiteral(
                        BytecodeArrayBuilder::CreateRegExpLiteral(
                            builder,
                            AstValueFactory::GetOneByteString(ast_factory, c"wide_literal".as_ptr()),
                            0,
                            0,
                        ),
                        0,
                        0,
                        0,
                    ),
                    0,
                )),
                0,
                0,
                0,
            )),
            reg,
            0,
            0,
        );
        // Emit load and store operations for module variables.
        BytecodeArrayBuilder::StoreModuleVariable(
            BytecodeArrayBuilder::StoreModuleVariable(
                BytecodeArrayBuilder::StoreModuleVariable(
                    BytecodeArrayBuilder::LoadModuleVariable(
                        BytecodeArrayBuilder::LoadModuleVariable(
                            BytecodeArrayBuilder::LoadModuleVariable(builder, -1, 42),
                            0,
                            42,
                        ),
                        1,
                        42,
                    ),
                    -1,
                    42,
                ),
                0,
                42,
            ),
            1,
            42,
        );
        // Emit generator operations.
        // We have to skip over suspend because it returns and marks the remaining
        // bytecode dead.
        let mut after_suspend = BytecodeLabel::new();
        BytecodeArrayBuilder::ResumeGenerator(
            BytecodeArrayBuilder::Bind(
                BytecodeArrayBuilder::SuspendGenerator(
                    BytecodeArrayBuilder::JumpIfTrue(
                        builder,
                        bytecode_array_builder_to_boolean_mode::kAlreadyBoolean,
                        &raw mut after_suspend,
                    ),
                    reg,
                    reg_list,
                    0,
                ),
                &raw mut after_suspend,
            ),
            reg,
            reg_list,
        );
        let gen_jump_table = BytecodeArrayBuilder::AllocateJumpTable(builder, 1, 0);
        BytecodeArrayBuilder::Bind_BytecodeJumpTable_ptr(
            BytecodeArrayBuilder::SwitchOnGeneratorState(builder, reg, gen_jump_table),
            gen_jump_table,
            0,
        );
        // Intrinsics handled by the interpreter.
        BytecodeArrayBuilder::CallRuntime_RegisterList(builder, Runtime::kInlineAsyncFunctionReject, reg_list);
        // Emit debugger bytecode.
        BytecodeArrayBuilder::Debugger(builder);
        // Emit SetPrototypeProperties bytecode.
        BytecodeArrayBuilder::SetPrototypeProperties(builder, 0, 0);
        // Emit abort bytecode.
        let mut after_abort = BytecodeLabel::new();
        BytecodeArrayBuilder::Bind(
            BytecodeArrayBuilder::Abort(
                BytecodeArrayBuilder::JumpIfNull(builder, &raw mut after_abort),
                abort_reason::kOperandIsASmi,
            ),
            &raw mut after_abort,
        );
        // Insert dummy ops to force longer jumps.
        for _ in 0..256i32 {
            BytecodeArrayBuilder::Debugger(builder);
        }
        // Emit block counter increments.
        BytecodeArrayBuilder::IncBlockCounter(builder, 0);
        // Bind labels for long jumps at the very end.
        let mut i: usize = 0;
        while i < size_of::<[i8; 12]>() {
            BytecodeArrayBuilder::Bind(builder, (&raw mut end as *mut BytecodeLabel).add(i));
            i = i.wrapping_add(1);
        }
        // Return must be the last instruction.
        BytecodeArrayBuilder::Return(builder);
        // Generate BytecodeArray.
        AstValueFactory::Internalize_Isolate(
            ast_factory,
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                WithDefaultPlatformMixin<Test>,
                0,
            >(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
            ),
        );
        let the_array =
            DirectHandle::<BytecodeArray>::internal_new_T_674_f08ef(BytecodeArrayBuilder::ToBytecodeArray_Isolate(
                builder,
                WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(
                    this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            ));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            BytecodeArray::frame_size(the_array.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            BytecodeArrayBuilder::total_register_count(builder).wrapping_mul(kSystemPointerSize),
        );
        rt::check!(_cmp, V8_Fatal, c"the_array->frame_size() == builder.total_register_count() * kSystemPointerSize");
        // Build scorecard of bytecodes encountered in the BytecodeArray.
        rt::local!(scorecard, vector_i32);
        vector_i32::__Cr_ctor_usize_b679f(
            scorecard,
            (Bytecodes::ToByte(bytecode::kLast) as i32).wrapping_add(1) as usize,
        );
        let _scorecard = rt::guard(scorecard);
        let mut final_bytecode = bytecode::kLdaZero;
        let mut i: i32 = 0;
        while i < BytecodeArray::length(the_array.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            let mut code = BytecodeArray::get(the_array.op_arrow().internal_op_arrow_const_e867b().op_arrow(), i);
            let p_11 = vector_i32::op_index(scorecard, code as usize);
            *p_11 = (*p_11).wrapping_add(1);
            final_bytecode = Bytecodes::FromByte(code);
            let mut operand_scale = operand_scale::kSingle;
            let mut prefix_offset: i32 = 0;
            if Bytecodes::IsPrefixScalingBytecode(final_bytecode) {
                operand_scale = Bytecodes::PrefixBytecodeToOperandScale(final_bytecode);
                prefix_offset = 1;
                code = BytecodeArray::get(
                    the_array.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    i.wrapping_add(1),
                );
                let p_12 = vector_i32::op_index(scorecard, code as usize);
                *p_12 = (*p_12).wrapping_add(1);
                final_bytecode = Bytecodes::FromByte(code);
            }
            i = i.wrapping_add(prefix_offset.wrapping_add(Bytecodes::Size(final_bytecode, operand_scale)));
        }
        // Insert entry for illegal bytecode as this is never willingly emitted.
        *vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kIllegal) as usize) = 1;
        // This bytecode is too inconvenient to test manually.
        *vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kFindNonDefaultConstructorOrConstruct) as usize) =
            1;
        let _cmp = base_CmpEQImpl_T_T_424_3247d(final_bytecode, bytecode::kReturn);
        rt::check!(_cmp, V8_Fatal, c"final_bytecode == Bytecode::kReturn");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            *vector_i32::op_index(scorecard, Bytecodes::ToByte(final_bytecode) as usize),
            1,
        );
        rt::check!(_cmp, V8_Fatal, c"scorecard[Bytecodes::ToByte(final_bytecode)] == 1");
        if !Bytecodes::IsDebugBreak(bytecode::kWide) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kWide)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kWide) as usize),
                    &1,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_13, Message);
                        rt::temp!(t_15, AssertHelper);
                        Message::ctor(t_13.p());
                        let a_14 = t_13.live() as *const Message;
                        AssertHelper::ctor(
                            t_15.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_15.live(), a_14);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kExtraWide) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kExtraWide)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kExtraWide) as usize),
                    &1,
                );
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_16, Message);
                        rt::temp!(t_18, AssertHelper);
                        Message::ctor(t_16.p());
                        let a_17 = t_16.live() as *const Message;
                        AssertHelper::ctor(
                            t_18.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_18.live(), a_17);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kDebugBreakWide) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kDebugBreakWide)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kDebugBreakWide) as usize),
                    &1,
                );
                let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_19, Message);
                        rt::temp!(t_21, AssertHelper);
                        Message::ctor(t_19.p());
                        let a_20 = t_19.live() as *const Message;
                        AssertHelper::ctor(
                            t_21.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_21.live(), a_20);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kDebugBreakExtraWide) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kDebugBreakExtraWide)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kDebugBreakExtraWide) as usize),
                    &1,
                );
                let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_22, Message);
                        rt::temp!(t_24, AssertHelper);
                        Message::ctor(t_22.p());
                        let a_23 = t_22.live() as *const Message;
                        AssertHelper::ctor(
                            t_24.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_24.live(), a_23);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kDebugBreak0) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kDebugBreak0)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kDebugBreak0) as usize),
                    &1,
                );
                let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_25, Message);
                        rt::temp!(t_27, AssertHelper);
                        Message::ctor(t_25.p());
                        let a_26 = t_25.live() as *const Message;
                        AssertHelper::ctor(
                            t_27.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_27.live(), a_26);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kDebugBreak1) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kDebugBreak1)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kDebugBreak1) as usize),
                    &1,
                );
                let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_28, Message);
                        rt::temp!(t_30, AssertHelper);
                        Message::ctor(t_28.p());
                        let a_29 = t_28.live() as *const Message;
                        AssertHelper::ctor(
                            t_30.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_30.live(), a_29);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kDebugBreak2) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kDebugBreak2)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kDebugBreak2) as usize),
                    &1,
                );
                let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_31, Message);
                        rt::temp!(t_33, AssertHelper);
                        Message::ctor(t_31.p());
                        let a_32 = t_31.live() as *const Message;
                        AssertHelper::ctor(
                            t_33.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_33.live(), a_32);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kDebugBreak3) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kDebugBreak3)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kDebugBreak3) as usize),
                    &1,
                );
                let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_34, Message);
                        rt::temp!(t_36, AssertHelper);
                        Message::ctor(t_34.p());
                        let a_35 = t_34.live() as *const Message;
                        AssertHelper::ctor(
                            t_36.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_36.live(), a_35);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kDebugBreak4) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kDebugBreak4)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kDebugBreak4) as usize),
                    &1,
                );
                let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_37, Message);
                        rt::temp!(t_39, AssertHelper);
                        Message::ctor(t_37.p());
                        let a_38 = t_37.live() as *const Message;
                        AssertHelper::ctor(
                            t_39.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_39.live(), a_38);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kDebugBreak5) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kDebugBreak5)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kDebugBreak5) as usize),
                    &1,
                );
                let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_40, Message);
                        rt::temp!(t_42, AssertHelper);
                        Message::ctor(t_40.p());
                        let a_41 = t_40.live() as *const Message;
                        AssertHelper::ctor(
                            t_42.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_42.live(), a_41);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kDebugBreak6) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kDebugBreak6)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kDebugBreak6) as usize),
                    &1,
                );
                let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_43, Message);
                        rt::temp!(t_45, AssertHelper);
                        Message::ctor(t_43.p());
                        let a_44 = t_43.live() as *const Message;
                        AssertHelper::ctor(
                            t_45.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_45.live(), a_44);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kLdar) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kLdar)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kLdar) as usize),
                    &1,
                );
                let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_46, Message);
                        rt::temp!(t_48, AssertHelper);
                        Message::ctor(t_46.p());
                        let a_47 = t_46.live() as *const Message;
                        AssertHelper::ctor(
                            t_48.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_48.live(), a_47);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kLdaZero) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kLdaZero)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kLdaZero) as usize),
                    &1,
                );
                let _gtest_ar_13 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_49, Message);
                        rt::temp!(t_51, AssertHelper);
                        Message::ctor(t_49.p());
                        let a_50 = t_49.live() as *const Message;
                        AssertHelper::ctor(
                            t_51.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_51.live(), a_50);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kLdaSmi) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kLdaSmi)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kLdaSmi) as usize),
                    &1,
                );
                let _gtest_ar_14 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_52, Message);
                        rt::temp!(t_54, AssertHelper);
                        Message::ctor(t_52.p());
                        let a_53 = t_52.live() as *const Message;
                        AssertHelper::ctor(
                            t_54.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_54.live(), a_53);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kLdaUndefined) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kLdaUndefined)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kLdaUndefined) as usize),
                    &1,
                );
                let _gtest_ar_15 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_55, Message);
                        rt::temp!(t_57, AssertHelper);
                        Message::ctor(t_55.p());
                        let a_56 = t_55.live() as *const Message;
                        AssertHelper::ctor(
                            t_57.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_57.live(), a_56);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kLdaNull) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kLdaNull)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kLdaNull) as usize),
                    &1,
                );
                let _gtest_ar_16 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_58, Message);
                        rt::temp!(t_60, AssertHelper);
                        Message::ctor(t_58.p());
                        let a_59 = t_58.live() as *const Message;
                        AssertHelper::ctor(
                            t_60.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_60.live(), a_59);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kLdaTheHole) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kLdaTheHole)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kLdaTheHole) as usize),
                    &1,
                );
                let _gtest_ar_17 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_61, Message);
                        rt::temp!(t_63, AssertHelper);
                        Message::ctor(t_61.p());
                        let a_62 = t_61.live() as *const Message;
                        AssertHelper::ctor(
                            t_63.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_63.live(), a_62);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kLdaTdzHole) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kLdaTdzHole)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kLdaTdzHole) as usize),
                    &1,
                );
                let _gtest_ar_18 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_64, Message);
                        rt::temp!(t_66, AssertHelper);
                        Message::ctor(t_64.p());
                        let a_65 = t_64.live() as *const Message;
                        AssertHelper::ctor(
                            t_66.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_66.live(), a_65);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kLdaTrue) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kLdaTrue)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kLdaTrue) as usize),
                    &1,
                );
                let _gtest_ar_19 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_67, Message);
                        rt::temp!(t_69, AssertHelper);
                        Message::ctor(t_67.p());
                        let a_68 = t_67.live() as *const Message;
                        AssertHelper::ctor(
                            t_69.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_69.live(), a_68);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kLdaFalse) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kLdaFalse)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kLdaFalse) as usize),
                    &1,
                );
                let _gtest_ar_20 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_70, Message);
                        rt::temp!(t_72, AssertHelper);
                        Message::ctor(t_70.p());
                        let a_71 = t_70.live() as *const Message;
                        AssertHelper::ctor(
                            t_72.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_72.live(), a_71);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kLdaConstant) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kLdaConstant)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kLdaConstant) as usize),
                    &1,
                );
                let _gtest_ar_21 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_73, Message);
                        rt::temp!(t_75, AssertHelper);
                        Message::ctor(t_73.p());
                        let a_74 = t_73.live() as *const Message;
                        AssertHelper::ctor(
                            t_75.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_75.live(), a_74);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kLdaContextSlotNoCell) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kLdaContextSlotNoCell)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kLdaContextSlotNoCell) as usize),
                    &1,
                );
                let _gtest_ar_22 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_76, Message);
                        rt::temp!(t_78, AssertHelper);
                        Message::ctor(t_76.p());
                        let a_77 = t_76.live() as *const Message;
                        AssertHelper::ctor(
                            t_78.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_78.live(), a_77);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kLdaContextSlot) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kLdaContextSlot)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kLdaContextSlot) as usize),
                    &1,
                );
                let _gtest_ar_23 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_79, Message);
                        rt::temp!(t_81, AssertHelper);
                        Message::ctor(t_79.p());
                        let a_80 = t_79.live() as *const Message;
                        AssertHelper::ctor(
                            t_81.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_81.live(), a_80);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kLdaImmutableContextSlot) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kLdaImmutableContextSlot)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kLdaImmutableContextSlot) as usize),
                    &1,
                );
                let _gtest_ar_24 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_82, Message);
                        rt::temp!(t_84, AssertHelper);
                        Message::ctor(t_82.p());
                        let a_83 = t_82.live() as *const Message;
                        AssertHelper::ctor(
                            t_84.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_84.live(), a_83);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kLdaCurrentContextSlotNoCell) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kLdaCurrentContextSlotNoCell)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kLdaCurrentContextSlotNoCell) as usize),
                    &1,
                );
                let _gtest_ar_25 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_85, Message);
                        rt::temp!(t_87, AssertHelper);
                        Message::ctor(t_85.p());
                        let a_86 = t_85.live() as *const Message;
                        AssertHelper::ctor(
                            t_87.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_87.live(), a_86);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kLdaCurrentContextSlot) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kLdaCurrentContextSlot)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kLdaCurrentContextSlot) as usize),
                    &1,
                );
                let _gtest_ar_26 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_88, Message);
                        rt::temp!(t_90, AssertHelper);
                        Message::ctor(t_88.p());
                        let a_89 = t_88.live() as *const Message;
                        AssertHelper::ctor(
                            t_90.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_90.live(), a_89);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kLdaImmutableCurrentContextSlot) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kLdaImmutableCurrentContextSlot)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(
                        scorecard,
                        Bytecodes::ToByte(bytecode::kLdaImmutableCurrentContextSlot) as usize,
                    ),
                    &1,
                );
                let _gtest_ar_27 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_91, Message);
                        rt::temp!(t_93, AssertHelper);
                        Message::ctor(t_91.p());
                        let a_92 = t_91.live() as *const Message;
                        AssertHelper::ctor(
                            t_93.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_93.live(), a_92);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kStar) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kStar)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kStar) as usize),
                    &1,
                );
                let _gtest_ar_28 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_94, Message);
                        rt::temp!(t_96, AssertHelper);
                        Message::ctor(t_94.p());
                        let a_95 = t_94.live() as *const Message;
                        AssertHelper::ctor(
                            t_96.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_96.live(), a_95);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kMov) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kMov)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kMov) as usize),
                    &1,
                );
                let _gtest_ar_29 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_97, Message);
                        rt::temp!(t_99, AssertHelper);
                        Message::ctor(t_97.p());
                        let a_98 = t_97.live() as *const Message;
                        AssertHelper::ctor(
                            t_99.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_99.live(), a_98);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kPushContext) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kPushContext)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kPushContext) as usize),
                    &1,
                );
                let _gtest_ar_30 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_100, Message);
                        rt::temp!(t_102, AssertHelper);
                        Message::ctor(t_100.p());
                        let a_101 = t_100.live() as *const Message;
                        AssertHelper::ctor(
                            t_102.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_102.live(), a_101);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kPopContext) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kPopContext)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kPopContext) as usize),
                    &1,
                );
                let _gtest_ar_31 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_103, Message);
                        rt::temp!(t_105, AssertHelper);
                        Message::ctor(t_103.p());
                        let a_104 = t_103.live() as *const Message;
                        AssertHelper::ctor(
                            t_105.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_105.live(), a_104);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kTestReferenceEqual) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kTestReferenceEqual)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kTestReferenceEqual) as usize),
                    &1,
                );
                let _gtest_ar_32 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_106, Message);
                        rt::temp!(t_108, AssertHelper);
                        Message::ctor(t_106.p());
                        let a_107 = t_106.live() as *const Message;
                        AssertHelper::ctor(
                            t_108.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_108.live(), a_107);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kTestUndetectable) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kTestUndetectable)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kTestUndetectable) as usize),
                    &1,
                );
                let _gtest_ar_33 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_109, Message);
                        rt::temp!(t_111, AssertHelper);
                        Message::ctor(t_109.p());
                        let a_110 = t_109.live() as *const Message;
                        AssertHelper::ctor(
                            t_111.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_111.live(), a_110);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kTestNull) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kTestNull)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kTestNull) as usize),
                    &1,
                );
                let _gtest_ar_34 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_112, Message);
                        rt::temp!(t_114, AssertHelper);
                        Message::ctor(t_112.p());
                        let a_113 = t_112.live() as *const Message;
                        AssertHelper::ctor(
                            t_114.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_114.live(), a_113);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kTestUndefined) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kTestUndefined)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kTestUndefined) as usize),
                    &1,
                );
                let _gtest_ar_35 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_115, Message);
                        rt::temp!(t_117, AssertHelper);
                        Message::ctor(t_115.p());
                        let a_116 = t_115.live() as *const Message;
                        AssertHelper::ctor(
                            t_117.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_117.live(), a_116);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kTestTypeOf) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kTestTypeOf)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kTestTypeOf) as usize),
                    &1,
                );
                let _gtest_ar_36 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_118, Message);
                        rt::temp!(t_120, AssertHelper);
                        Message::ctor(t_118.p());
                        let a_119 = t_118.live() as *const Message;
                        AssertHelper::ctor(
                            t_120.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_120.live(), a_119);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kLdaGlobal) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kLdaGlobal)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kLdaGlobal) as usize),
                    &1,
                );
                let _gtest_ar_37 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_121, Message);
                        rt::temp!(t_123, AssertHelper);
                        Message::ctor(t_121.p());
                        let a_122 = t_121.live() as *const Message;
                        AssertHelper::ctor(
                            t_123.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_123.live(), a_122);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kLdaGlobalInsideTypeof) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kLdaGlobalInsideTypeof)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kLdaGlobalInsideTypeof) as usize),
                    &1,
                );
                let _gtest_ar_38 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_124, Message);
                        rt::temp!(t_126, AssertHelper);
                        Message::ctor(t_124.p());
                        let a_125 = t_124.live() as *const Message;
                        AssertHelper::ctor(
                            t_126.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_126.live(), a_125);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kStaGlobal) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kStaGlobal)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kStaGlobal) as usize),
                    &1,
                );
                let _gtest_ar_39 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_127, Message);
                        rt::temp!(t_129, AssertHelper);
                        Message::ctor(t_127.p());
                        let a_128 = t_127.live() as *const Message;
                        AssertHelper::ctor(
                            t_129.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_129.live(), a_128);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kStaContextSlotNoCell) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kStaContextSlotNoCell)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kStaContextSlotNoCell) as usize),
                    &1,
                );
                let _gtest_ar_40 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_130, Message);
                        rt::temp!(t_132, AssertHelper);
                        Message::ctor(t_130.p());
                        let a_131 = t_130.live() as *const Message;
                        AssertHelper::ctor(
                            t_132.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_132.live(), a_131);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kStaCurrentContextSlotNoCell) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kStaCurrentContextSlotNoCell)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kStaCurrentContextSlotNoCell) as usize),
                    &1,
                );
                let _gtest_ar_41 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_133, Message);
                        rt::temp!(t_135, AssertHelper);
                        Message::ctor(t_133.p());
                        let a_134 = t_133.live() as *const Message;
                        AssertHelper::ctor(
                            t_135.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_135.live(), a_134);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kStaContextSlot) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kStaContextSlot)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kStaContextSlot) as usize),
                    &1,
                );
                let _gtest_ar_42 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_136, Message);
                        rt::temp!(t_138, AssertHelper);
                        Message::ctor(t_136.p());
                        let a_137 = t_136.live() as *const Message;
                        AssertHelper::ctor(
                            t_138.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_138.live(), a_137);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kStaCurrentContextSlot) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kStaCurrentContextSlot)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kStaCurrentContextSlot) as usize),
                    &1,
                );
                let _gtest_ar_43 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_139, Message);
                        rt::temp!(t_141, AssertHelper);
                        Message::ctor(t_139.p());
                        let a_140 = t_139.live() as *const Message;
                        AssertHelper::ctor(
                            t_141.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_141.live(), a_140);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kLdaLookupSlot) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kLdaLookupSlot)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kLdaLookupSlot) as usize),
                    &1,
                );
                let _gtest_ar_44 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_142, Message);
                        rt::temp!(t_144, AssertHelper);
                        Message::ctor(t_142.p());
                        let a_143 = t_142.live() as *const Message;
                        AssertHelper::ctor(
                            t_144.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_144.live(), a_143);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kLdaLookupContextSlotNoCell) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kLdaLookupContextSlotNoCell)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kLdaLookupContextSlotNoCell) as usize),
                    &1,
                );
                let _gtest_ar_45 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_145, Message);
                        rt::temp!(t_147, AssertHelper);
                        Message::ctor(t_145.p());
                        let a_146 = t_145.live() as *const Message;
                        AssertHelper::ctor(
                            t_147.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_147.live(), a_146);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kLdaLookupContextSlot) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kLdaLookupContextSlot)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kLdaLookupContextSlot) as usize),
                    &1,
                );
                let _gtest_ar_46 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_148, Message);
                        rt::temp!(t_150, AssertHelper);
                        Message::ctor(t_148.p());
                        let a_149 = t_148.live() as *const Message;
                        AssertHelper::ctor(
                            t_150.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_150.live(), a_149);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kLdaLookupGlobalSlot) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kLdaLookupGlobalSlot)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kLdaLookupGlobalSlot) as usize),
                    &1,
                );
                let _gtest_ar_47 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_151, Message);
                        rt::temp!(t_153, AssertHelper);
                        Message::ctor(t_151.p());
                        let a_152 = t_151.live() as *const Message;
                        AssertHelper::ctor(
                            t_153.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_153.live(), a_152);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kLdaLookupSlotInsideTypeof) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kLdaLookupSlotInsideTypeof)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kLdaLookupSlotInsideTypeof) as usize),
                    &1,
                );
                let _gtest_ar_48 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_154, Message);
                        rt::temp!(t_156, AssertHelper);
                        Message::ctor(t_154.p());
                        let a_155 = t_154.live() as *const Message;
                        AssertHelper::ctor(
                            t_156.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_156.live(), a_155);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kLdaLookupContextSlotNoCellInsideTypeof) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kLdaLookupContextSlotNoCellInsideTypeof)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(
                        scorecard,
                        Bytecodes::ToByte(bytecode::kLdaLookupContextSlotNoCellInsideTypeof) as usize,
                    ),
                    &1,
                );
                let _gtest_ar_49 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_157, Message);
                        rt::temp!(t_159, AssertHelper);
                        Message::ctor(t_157.p());
                        let a_158 = t_157.live() as *const Message;
                        AssertHelper::ctor(
                            t_159.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_159.live(), a_158);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kLdaLookupContextSlotInsideTypeof) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kLdaLookupContextSlotInsideTypeof)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(
                        scorecard,
                        Bytecodes::ToByte(bytecode::kLdaLookupContextSlotInsideTypeof) as usize,
                    ),
                    &1,
                );
                let _gtest_ar_50 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_160, Message);
                        rt::temp!(t_162, AssertHelper);
                        Message::ctor(t_160.p());
                        let a_161 = t_160.live() as *const Message;
                        AssertHelper::ctor(
                            t_162.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_162.live(), a_161);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kLdaLookupGlobalSlotInsideTypeof) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kLdaLookupGlobalSlotInsideTypeof)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(
                        scorecard,
                        Bytecodes::ToByte(bytecode::kLdaLookupGlobalSlotInsideTypeof) as usize,
                    ),
                    &1,
                );
                let _gtest_ar_51 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_163, Message);
                        rt::temp!(t_165, AssertHelper);
                        Message::ctor(t_163.p());
                        let a_164 = t_163.live() as *const Message;
                        AssertHelper::ctor(
                            t_165.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_165.live(), a_164);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kStaLookupSlot) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kStaLookupSlot)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kStaLookupSlot) as usize),
                    &1,
                );
                let _gtest_ar_52 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_166, Message);
                        rt::temp!(t_168, AssertHelper);
                        Message::ctor(t_166.p());
                        let a_167 = t_166.live() as *const Message;
                        AssertHelper::ctor(
                            t_168.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_168.live(), a_167);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kGetNamedProperty) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kGetNamedProperty)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kGetNamedProperty) as usize),
                    &1,
                );
                let _gtest_ar_53 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_169, Message);
                        rt::temp!(t_171, AssertHelper);
                        Message::ctor(t_169.p());
                        let a_170 = t_169.live() as *const Message;
                        AssertHelper::ctor(
                            t_171.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_171.live(), a_170);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kGetNamedPropertyFromSuper) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kGetNamedPropertyFromSuper)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kGetNamedPropertyFromSuper) as usize),
                    &1,
                );
                let _gtest_ar_54 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_172, Message);
                        rt::temp!(t_174, AssertHelper);
                        Message::ctor(t_172.p());
                        let a_173 = t_172.live() as *const Message;
                        AssertHelper::ctor(
                            t_174.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_174.live(), a_173);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kGetKeyedProperty) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kGetKeyedProperty)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kGetKeyedProperty) as usize),
                    &1,
                );
                let _gtest_ar_55 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_175, Message);
                        rt::temp!(t_177, AssertHelper);
                        Message::ctor(t_175.p());
                        let a_176 = t_175.live() as *const Message;
                        AssertHelper::ctor(
                            t_177.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_177.live(), a_176);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kGetEnumeratedKeyedProperty) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kGetEnumeratedKeyedProperty)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kGetEnumeratedKeyedProperty) as usize),
                    &1,
                );
                let _gtest_ar_56 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_178, Message);
                        rt::temp!(t_180, AssertHelper);
                        Message::ctor(t_178.p());
                        let a_179 = t_178.live() as *const Message;
                        AssertHelper::ctor(
                            t_180.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_180.live(), a_179);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kGetPrivateField) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kGetPrivateField)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kGetPrivateField) as usize),
                    &1,
                );
                let _gtest_ar_57 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_181, Message);
                        rt::temp!(t_183, AssertHelper);
                        Message::ctor(t_181.p());
                        let a_182 = t_181.live() as *const Message;
                        AssertHelper::ctor(
                            t_183.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_183.live(), a_182);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kLdaModuleVariable) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kLdaModuleVariable)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kLdaModuleVariable) as usize),
                    &1,
                );
                let _gtest_ar_58 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_184, Message);
                        rt::temp!(t_186, AssertHelper);
                        Message::ctor(t_184.p());
                        let a_185 = t_184.live() as *const Message;
                        AssertHelper::ctor(
                            t_186.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_186.live(), a_185);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kStaModuleVariable) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kStaModuleVariable)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kStaModuleVariable) as usize),
                    &1,
                );
                let _gtest_ar_59 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_187, Message);
                        rt::temp!(t_189, AssertHelper);
                        Message::ctor(t_187.p());
                        let a_188 = t_187.live() as *const Message;
                        AssertHelper::ctor(
                            t_189.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_189.live(), a_188);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kSetNamedProperty) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kSetNamedProperty)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kSetNamedProperty) as usize),
                    &1,
                );
                let _gtest_ar_60 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_190, Message);
                        rt::temp!(t_192, AssertHelper);
                        Message::ctor(t_190.p());
                        let a_191 = t_190.live() as *const Message;
                        AssertHelper::ctor(
                            t_192.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_192.live(), a_191);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kDefineNamedOwnProperty) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kDefineNamedOwnProperty)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kDefineNamedOwnProperty) as usize),
                    &1,
                );
                let _gtest_ar_61 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_193, Message);
                        rt::temp!(t_195, AssertHelper);
                        Message::ctor(t_193.p());
                        let a_194 = t_193.live() as *const Message;
                        AssertHelper::ctor(
                            t_195.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_195.live(), a_194);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kDefineNamedOwnPropertyInLiteral) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kDefineNamedOwnPropertyInLiteral)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(
                        scorecard,
                        Bytecodes::ToByte(bytecode::kDefineNamedOwnPropertyInLiteral) as usize,
                    ),
                    &1,
                );
                let _gtest_ar_62 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_196, Message);
                        rt::temp!(t_198, AssertHelper);
                        Message::ctor(t_196.p());
                        let a_197 = t_196.live() as *const Message;
                        AssertHelper::ctor(
                            t_198.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_198.live(), a_197);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kSetKeyedProperty) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kSetKeyedProperty)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kSetKeyedProperty) as usize),
                    &1,
                );
                let _gtest_ar_63 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_199, Message);
                        rt::temp!(t_201, AssertHelper);
                        Message::ctor(t_199.p());
                        let a_200 = t_199.live() as *const Message;
                        AssertHelper::ctor(
                            t_201.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_201.live(), a_200);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kDefineKeyedOwnProperty) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kDefineKeyedOwnProperty)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kDefineKeyedOwnProperty) as usize),
                    &1,
                );
                let _gtest_ar_64 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_202, Message);
                        rt::temp!(t_204, AssertHelper);
                        Message::ctor(t_202.p());
                        let a_203 = t_202.live() as *const Message;
                        AssertHelper::ctor(
                            t_204.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_204.live(), a_203);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kStaInArrayLiteral) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kStaInArrayLiteral)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kStaInArrayLiteral) as usize),
                    &1,
                );
                let _gtest_ar_65 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_205, Message);
                        rt::temp!(t_207, AssertHelper);
                        Message::ctor(t_205.p());
                        let a_206 = t_205.live() as *const Message;
                        AssertHelper::ctor(
                            t_207.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_207.live(), a_206);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kDefineKeyedOwnPropertyInLiteral) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kDefineKeyedOwnPropertyInLiteral)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(
                        scorecard,
                        Bytecodes::ToByte(bytecode::kDefineKeyedOwnPropertyInLiteral) as usize,
                    ),
                    &1,
                );
                let _gtest_ar_66 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_208, Message);
                        rt::temp!(t_210, AssertHelper);
                        Message::ctor(t_208.p());
                        let a_209 = t_208.live() as *const Message;
                        AssertHelper::ctor(
                            t_210.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_210.live(), a_209);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kSetPrototypeProperties) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kSetPrototypeProperties)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kSetPrototypeProperties) as usize),
                    &1,
                );
                let _gtest_ar_67 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_211, Message);
                        rt::temp!(t_213, AssertHelper);
                        Message::ctor(t_211.p());
                        let a_212 = t_211.live() as *const Message;
                        AssertHelper::ctor(
                            t_213.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_213.live(), a_212);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kSetPrivateField) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kSetPrivateField)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kSetPrivateField) as usize),
                    &1,
                );
                let _gtest_ar_68 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_214, Message);
                        rt::temp!(t_216, AssertHelper);
                        Message::ctor(t_214.p());
                        let a_215 = t_214.live() as *const Message;
                        AssertHelper::ctor(
                            t_216.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_216.live(), a_215);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kAdd) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kAdd)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kAdd) as usize),
                    &1,
                );
                let _gtest_ar_69 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_217, Message);
                        rt::temp!(t_219, AssertHelper);
                        Message::ctor(t_217.p());
                        let a_218 = t_217.live() as *const Message;
                        AssertHelper::ctor(
                            t_219.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_219.live(), a_218);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kSub) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kSub)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kSub) as usize),
                    &1,
                );
                let _gtest_ar_70 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_220, Message);
                        rt::temp!(t_222, AssertHelper);
                        Message::ctor(t_220.p());
                        let a_221 = t_220.live() as *const Message;
                        AssertHelper::ctor(
                            t_222.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_222.live(), a_221);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kMul) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kMul)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kMul) as usize),
                    &1,
                );
                let _gtest_ar_71 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_223, Message);
                        rt::temp!(t_225, AssertHelper);
                        Message::ctor(t_223.p());
                        let a_224 = t_223.live() as *const Message;
                        AssertHelper::ctor(
                            t_225.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_225.live(), a_224);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kDiv) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kDiv)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kDiv) as usize),
                    &1,
                );
                let _gtest_ar_72 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_226, Message);
                        rt::temp!(t_228, AssertHelper);
                        Message::ctor(t_226.p());
                        let a_227 = t_226.live() as *const Message;
                        AssertHelper::ctor(
                            t_228.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_228.live(), a_227);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kMod) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kMod)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kMod) as usize),
                    &1,
                );
                let _gtest_ar_73 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_229, Message);
                        rt::temp!(t_231, AssertHelper);
                        Message::ctor(t_229.p());
                        let a_230 = t_229.live() as *const Message;
                        AssertHelper::ctor(
                            t_231.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_231.live(), a_230);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kExp) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kExp)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kExp) as usize),
                    &1,
                );
                let _gtest_ar_74 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_232, Message);
                        rt::temp!(t_234, AssertHelper);
                        Message::ctor(t_232.p());
                        let a_233 = t_232.live() as *const Message;
                        AssertHelper::ctor(
                            t_234.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_234.live(), a_233);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kBitwiseOr) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kBitwiseOr)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kBitwiseOr) as usize),
                    &1,
                );
                let _gtest_ar_75 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_235, Message);
                        rt::temp!(t_237, AssertHelper);
                        Message::ctor(t_235.p());
                        let a_236 = t_235.live() as *const Message;
                        AssertHelper::ctor(
                            t_237.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_237.live(), a_236);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kBitwiseXor) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kBitwiseXor)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kBitwiseXor) as usize),
                    &1,
                );
                let _gtest_ar_76 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_238, Message);
                        rt::temp!(t_240, AssertHelper);
                        Message::ctor(t_238.p());
                        let a_239 = t_238.live() as *const Message;
                        AssertHelper::ctor(
                            t_240.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_240.live(), a_239);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kBitwiseAnd) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kBitwiseAnd)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kBitwiseAnd) as usize),
                    &1,
                );
                let _gtest_ar_77 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_241, Message);
                        rt::temp!(t_243, AssertHelper);
                        Message::ctor(t_241.p());
                        let a_242 = t_241.live() as *const Message;
                        AssertHelper::ctor(
                            t_243.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_243.live(), a_242);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kShiftLeft) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kShiftLeft)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kShiftLeft) as usize),
                    &1,
                );
                let _gtest_ar_78 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_244, Message);
                        rt::temp!(t_246, AssertHelper);
                        Message::ctor(t_244.p());
                        let a_245 = t_244.live() as *const Message;
                        AssertHelper::ctor(
                            t_246.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_246.live(), a_245);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kShiftRight) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kShiftRight)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kShiftRight) as usize),
                    &1,
                );
                let _gtest_ar_79 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_247, Message);
                        rt::temp!(t_249, AssertHelper);
                        Message::ctor(t_247.p());
                        let a_248 = t_247.live() as *const Message;
                        AssertHelper::ctor(
                            t_249.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_249.live(), a_248);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kShiftRightLogical) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kShiftRightLogical)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kShiftRightLogical) as usize),
                    &1,
                );
                let _gtest_ar_80 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_250, Message);
                        rt::temp!(t_252, AssertHelper);
                        Message::ctor(t_250.p());
                        let a_251 = t_250.live() as *const Message;
                        AssertHelper::ctor(
                            t_252.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_252.live(), a_251);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kAdd_StringConstant_Internalize) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kAdd_StringConstant_Internalize)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(
                        scorecard,
                        Bytecodes::ToByte(bytecode::kAdd_StringConstant_Internalize) as usize,
                    ),
                    &1,
                );
                let _gtest_ar_81 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_253, Message);
                        rt::temp!(t_255, AssertHelper);
                        Message::ctor(t_253.p());
                        let a_254 = t_253.live() as *const Message;
                        AssertHelper::ctor(
                            t_255.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_255.live(), a_254);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kAddSmi) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kAddSmi)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kAddSmi) as usize),
                    &1,
                );
                let _gtest_ar_82 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_256, Message);
                        rt::temp!(t_258, AssertHelper);
                        Message::ctor(t_256.p());
                        let a_257 = t_256.live() as *const Message;
                        AssertHelper::ctor(
                            t_258.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_258.live(), a_257);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kSubSmi) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kSubSmi)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kSubSmi) as usize),
                    &1,
                );
                let _gtest_ar_83 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_259, Message);
                        rt::temp!(t_261, AssertHelper);
                        Message::ctor(t_259.p());
                        let a_260 = t_259.live() as *const Message;
                        AssertHelper::ctor(
                            t_261.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_261.live(), a_260);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kMulSmi) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kMulSmi)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kMulSmi) as usize),
                    &1,
                );
                let _gtest_ar_84 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_262, Message);
                        rt::temp!(t_264, AssertHelper);
                        Message::ctor(t_262.p());
                        let a_263 = t_262.live() as *const Message;
                        AssertHelper::ctor(
                            t_264.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_264.live(), a_263);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kDivSmi) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kDivSmi)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kDivSmi) as usize),
                    &1,
                );
                let _gtest_ar_85 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_265, Message);
                        rt::temp!(t_267, AssertHelper);
                        Message::ctor(t_265.p());
                        let a_266 = t_265.live() as *const Message;
                        AssertHelper::ctor(
                            t_267.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_267.live(), a_266);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kModSmi) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kModSmi)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kModSmi) as usize),
                    &1,
                );
                let _gtest_ar_86 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_268, Message);
                        rt::temp!(t_270, AssertHelper);
                        Message::ctor(t_268.p());
                        let a_269 = t_268.live() as *const Message;
                        AssertHelper::ctor(
                            t_270.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_270.live(), a_269);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kExpSmi) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kExpSmi)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kExpSmi) as usize),
                    &1,
                );
                let _gtest_ar_87 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_271, Message);
                        rt::temp!(t_273, AssertHelper);
                        Message::ctor(t_271.p());
                        let a_272 = t_271.live() as *const Message;
                        AssertHelper::ctor(
                            t_273.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_273.live(), a_272);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kBitwiseOrSmi) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kBitwiseOrSmi)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kBitwiseOrSmi) as usize),
                    &1,
                );
                let _gtest_ar_88 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_274, Message);
                        rt::temp!(t_276, AssertHelper);
                        Message::ctor(t_274.p());
                        let a_275 = t_274.live() as *const Message;
                        AssertHelper::ctor(
                            t_276.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_276.live(), a_275);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kBitwiseXorSmi) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kBitwiseXorSmi)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kBitwiseXorSmi) as usize),
                    &1,
                );
                let _gtest_ar_89 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_277, Message);
                        rt::temp!(t_279, AssertHelper);
                        Message::ctor(t_277.p());
                        let a_278 = t_277.live() as *const Message;
                        AssertHelper::ctor(
                            t_279.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_279.live(), a_278);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kBitwiseAndSmi) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kBitwiseAndSmi)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kBitwiseAndSmi) as usize),
                    &1,
                );
                let _gtest_ar_90 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_280, Message);
                        rt::temp!(t_282, AssertHelper);
                        Message::ctor(t_280.p());
                        let a_281 = t_280.live() as *const Message;
                        AssertHelper::ctor(
                            t_282.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_282.live(), a_281);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kShiftLeftSmi) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kShiftLeftSmi)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kShiftLeftSmi) as usize),
                    &1,
                );
                let _gtest_ar_91 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_283, Message);
                        rt::temp!(t_285, AssertHelper);
                        Message::ctor(t_283.p());
                        let a_284 = t_283.live() as *const Message;
                        AssertHelper::ctor(
                            t_285.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_285.live(), a_284);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kShiftRightSmi) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kShiftRightSmi)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kShiftRightSmi) as usize),
                    &1,
                );
                let _gtest_ar_92 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_286, Message);
                        rt::temp!(t_288, AssertHelper);
                        Message::ctor(t_286.p());
                        let a_287 = t_286.live() as *const Message;
                        AssertHelper::ctor(
                            t_288.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_288.live(), a_287);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kShiftRightLogicalSmi) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kShiftRightLogicalSmi)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kShiftRightLogicalSmi) as usize),
                    &1,
                );
                let _gtest_ar_93 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_289, Message);
                        rt::temp!(t_291, AssertHelper);
                        Message::ctor(t_289.p());
                        let a_290 = t_289.live() as *const Message;
                        AssertHelper::ctor(
                            t_291.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_291.live(), a_290);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kInc) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kInc)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kInc) as usize),
                    &1,
                );
                let _gtest_ar_94 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_292, Message);
                        rt::temp!(t_294, AssertHelper);
                        Message::ctor(t_292.p());
                        let a_293 = t_292.live() as *const Message;
                        AssertHelper::ctor(
                            t_294.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_294.live(), a_293);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kDec) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kDec)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kDec) as usize),
                    &1,
                );
                let _gtest_ar_95 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_295, Message);
                        rt::temp!(t_297, AssertHelper);
                        Message::ctor(t_295.p());
                        let a_296 = t_295.live() as *const Message;
                        AssertHelper::ctor(
                            t_297.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_297.live(), a_296);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kNegate) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kNegate)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kNegate) as usize),
                    &1,
                );
                let _gtest_ar_96 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_298, Message);
                        rt::temp!(t_300, AssertHelper);
                        Message::ctor(t_298.p());
                        let a_299 = t_298.live() as *const Message;
                        AssertHelper::ctor(
                            t_300.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_300.live(), a_299);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kBitwiseNot) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kBitwiseNot)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kBitwiseNot) as usize),
                    &1,
                );
                let _gtest_ar_97 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_301, Message);
                        rt::temp!(t_303, AssertHelper);
                        Message::ctor(t_301.p());
                        let a_302 = t_301.live() as *const Message;
                        AssertHelper::ctor(
                            t_303.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_303.live(), a_302);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kToBooleanLogicalNot) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kToBooleanLogicalNot)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kToBooleanLogicalNot) as usize),
                    &1,
                );
                let _gtest_ar_98 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_304, Message);
                        rt::temp!(t_306, AssertHelper);
                        Message::ctor(t_304.p());
                        let a_305 = t_304.live() as *const Message;
                        AssertHelper::ctor(
                            t_306.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_306.live(), a_305);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kLogicalNot) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kLogicalNot)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kLogicalNot) as usize),
                    &1,
                );
                let _gtest_ar_99 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_307, Message);
                        rt::temp!(t_309, AssertHelper);
                        Message::ctor(t_307.p());
                        let a_308 = t_307.live() as *const Message;
                        AssertHelper::ctor(
                            t_309.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_309.live(), a_308);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kTypeOf) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kTypeOf)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kTypeOf) as usize),
                    &1,
                );
                let _gtest_ar_100 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_310, Message);
                        rt::temp!(t_312, AssertHelper);
                        Message::ctor(t_310.p());
                        let a_311 = t_310.live() as *const Message;
                        AssertHelper::ctor(
                            t_312.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_312.live(), a_311);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kDeletePropertyStrict) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kDeletePropertyStrict)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kDeletePropertyStrict) as usize),
                    &1,
                );
                let _gtest_ar_101 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_313, Message);
                        rt::temp!(t_315, AssertHelper);
                        Message::ctor(t_313.p());
                        let a_314 = t_313.live() as *const Message;
                        AssertHelper::ctor(
                            t_315.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_315.live(), a_314);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kDeletePropertySloppy) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kDeletePropertySloppy)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kDeletePropertySloppy) as usize),
                    &1,
                );
                let _gtest_ar_102 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_316, Message);
                        rt::temp!(t_318, AssertHelper);
                        Message::ctor(t_316.p());
                        let a_317 = t_316.live() as *const Message;
                        AssertHelper::ctor(
                            t_318.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_318.live(), a_317);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kGetSuperConstructor) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kGetSuperConstructor)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kGetSuperConstructor) as usize),
                    &1,
                );
                let _gtest_ar_103 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_319, Message);
                        rt::temp!(t_321, AssertHelper);
                        Message::ctor(t_319.p());
                        let a_320 = t_319.live() as *const Message;
                        AssertHelper::ctor(
                            t_321.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_321.live(), a_320);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kFindNonDefaultConstructorOrConstruct) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kFindNonDefaultConstructorOrConstruct)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(
                        scorecard,
                        Bytecodes::ToByte(bytecode::kFindNonDefaultConstructorOrConstruct) as usize,
                    ),
                    &1,
                );
                let _gtest_ar_104 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_322, Message);
                        rt::temp!(t_324, AssertHelper);
                        Message::ctor(t_322.p());
                        let a_323 = t_322.live() as *const Message;
                        AssertHelper::ctor(
                            t_324.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_324.live(), a_323);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kCallAnyReceiver) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kCallAnyReceiver)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kCallAnyReceiver) as usize),
                    &1,
                );
                let _gtest_ar_105 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_325, Message);
                        rt::temp!(t_327, AssertHelper);
                        Message::ctor(t_325.p());
                        let a_326 = t_325.live() as *const Message;
                        AssertHelper::ctor(
                            t_327.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_327.live(), a_326);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kCallProperty) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kCallProperty)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kCallProperty) as usize),
                    &1,
                );
                let _gtest_ar_106 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_328, Message);
                        rt::temp!(t_330, AssertHelper);
                        Message::ctor(t_328.p());
                        let a_329 = t_328.live() as *const Message;
                        AssertHelper::ctor(
                            t_330.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_330.live(), a_329);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kCallProperty0) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kCallProperty0)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kCallProperty0) as usize),
                    &1,
                );
                let _gtest_ar_107 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_331, Message);
                        rt::temp!(t_333, AssertHelper);
                        Message::ctor(t_331.p());
                        let a_332 = t_331.live() as *const Message;
                        AssertHelper::ctor(
                            t_333.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_333.live(), a_332);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kCallProperty1) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kCallProperty1)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kCallProperty1) as usize),
                    &1,
                );
                let _gtest_ar_108 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_334, Message);
                        rt::temp!(t_336, AssertHelper);
                        Message::ctor(t_334.p());
                        let a_335 = t_334.live() as *const Message;
                        AssertHelper::ctor(
                            t_336.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_336.live(), a_335);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kCallProperty2) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kCallProperty2)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kCallProperty2) as usize),
                    &1,
                );
                let _gtest_ar_109 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_337, Message);
                        rt::temp!(t_339, AssertHelper);
                        Message::ctor(t_337.p());
                        let a_338 = t_337.live() as *const Message;
                        AssertHelper::ctor(
                            t_339.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_339.live(), a_338);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kCallUndefinedReceiver) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kCallUndefinedReceiver)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kCallUndefinedReceiver) as usize),
                    &1,
                );
                let _gtest_ar_110 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_340, Message);
                        rt::temp!(t_342, AssertHelper);
                        Message::ctor(t_340.p());
                        let a_341 = t_340.live() as *const Message;
                        AssertHelper::ctor(
                            t_342.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_342.live(), a_341);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kCallUndefinedReceiver0) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kCallUndefinedReceiver0)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kCallUndefinedReceiver0) as usize),
                    &1,
                );
                let _gtest_ar_111 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_343, Message);
                        rt::temp!(t_345, AssertHelper);
                        Message::ctor(t_343.p());
                        let a_344 = t_343.live() as *const Message;
                        AssertHelper::ctor(
                            t_345.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_345.live(), a_344);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kCallUndefinedReceiver1) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kCallUndefinedReceiver1)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kCallUndefinedReceiver1) as usize),
                    &1,
                );
                let _gtest_ar_112 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_346, Message);
                        rt::temp!(t_348, AssertHelper);
                        Message::ctor(t_346.p());
                        let a_347 = t_346.live() as *const Message;
                        AssertHelper::ctor(
                            t_348.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_348.live(), a_347);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kCallUndefinedReceiver2) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kCallUndefinedReceiver2)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kCallUndefinedReceiver2) as usize),
                    &1,
                );
                let _gtest_ar_113 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_349, Message);
                        rt::temp!(t_351, AssertHelper);
                        Message::ctor(t_349.p());
                        let a_350 = t_349.live() as *const Message;
                        AssertHelper::ctor(
                            t_351.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_351.live(), a_350);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kCallWithSpread) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kCallWithSpread)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kCallWithSpread) as usize),
                    &1,
                );
                let _gtest_ar_114 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_352, Message);
                        rt::temp!(t_354, AssertHelper);
                        Message::ctor(t_352.p());
                        let a_353 = t_352.live() as *const Message;
                        AssertHelper::ctor(
                            t_354.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_354.live(), a_353);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kCallRuntime) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kCallRuntime)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kCallRuntime) as usize),
                    &1,
                );
                let _gtest_ar_115 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_355, Message);
                        rt::temp!(t_357, AssertHelper);
                        Message::ctor(t_355.p());
                        let a_356 = t_355.live() as *const Message;
                        AssertHelper::ctor(
                            t_357.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_357.live(), a_356);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kCallRuntimeForPair) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kCallRuntimeForPair)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kCallRuntimeForPair) as usize),
                    &1,
                );
                let _gtest_ar_116 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_358, Message);
                        rt::temp!(t_360, AssertHelper);
                        Message::ctor(t_358.p());
                        let a_359 = t_358.live() as *const Message;
                        AssertHelper::ctor(
                            t_360.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_360.live(), a_359);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kCallJSRuntime) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kCallJSRuntime)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kCallJSRuntime) as usize),
                    &1,
                );
                let _gtest_ar_117 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_361, Message);
                        rt::temp!(t_363, AssertHelper);
                        Message::ctor(t_361.p());
                        let a_362 = t_361.live() as *const Message;
                        AssertHelper::ctor(
                            t_363.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_363.live(), a_362);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kInvokeIntrinsic) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kInvokeIntrinsic)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kInvokeIntrinsic) as usize),
                    &1,
                );
                let _gtest_ar_118 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_364, Message);
                        rt::temp!(t_366, AssertHelper);
                        Message::ctor(t_364.p());
                        let a_365 = t_364.live() as *const Message;
                        AssertHelper::ctor(
                            t_366.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_366.live(), a_365);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kConstruct) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kConstruct)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kConstruct) as usize),
                    &1,
                );
                let _gtest_ar_119 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_367, Message);
                        rt::temp!(t_369, AssertHelper);
                        Message::ctor(t_367.p());
                        let a_368 = t_367.live() as *const Message;
                        AssertHelper::ctor(
                            t_369.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_369.live(), a_368);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kConstructWithSpread) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kConstructWithSpread)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kConstructWithSpread) as usize),
                    &1,
                );
                let _gtest_ar_120 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_370, Message);
                        rt::temp!(t_372, AssertHelper);
                        Message::ctor(t_370.p());
                        let a_371 = t_370.live() as *const Message;
                        AssertHelper::ctor(
                            t_372.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_372.live(), a_371);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kConstructForwardAllArgs) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kConstructForwardAllArgs)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kConstructForwardAllArgs) as usize),
                    &1,
                );
                let _gtest_ar_121 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_373, Message);
                        rt::temp!(t_375, AssertHelper);
                        Message::ctor(t_373.p());
                        let a_374 = t_373.live() as *const Message;
                        AssertHelper::ctor(
                            t_375.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_375.live(), a_374);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kTestEqual) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kTestEqual)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kTestEqual) as usize),
                    &1,
                );
                let _gtest_ar_122 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_376, Message);
                        rt::temp!(t_378, AssertHelper);
                        Message::ctor(t_376.p());
                        let a_377 = t_376.live() as *const Message;
                        AssertHelper::ctor(
                            t_378.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_378.live(), a_377);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kTestEqualStrict) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kTestEqualStrict)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kTestEqualStrict) as usize),
                    &1,
                );
                let _gtest_ar_123 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_379, Message);
                        rt::temp!(t_381, AssertHelper);
                        Message::ctor(t_379.p());
                        let a_380 = t_379.live() as *const Message;
                        AssertHelper::ctor(
                            t_381.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_381.live(), a_380);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kTestLessThan) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kTestLessThan)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kTestLessThan) as usize),
                    &1,
                );
                let _gtest_ar_124 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_382, Message);
                        rt::temp!(t_384, AssertHelper);
                        Message::ctor(t_382.p());
                        let a_383 = t_382.live() as *const Message;
                        AssertHelper::ctor(
                            t_384.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_384.live(), a_383);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kTestGreaterThan) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kTestGreaterThan)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kTestGreaterThan) as usize),
                    &1,
                );
                let _gtest_ar_125 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_385, Message);
                        rt::temp!(t_387, AssertHelper);
                        Message::ctor(t_385.p());
                        let a_386 = t_385.live() as *const Message;
                        AssertHelper::ctor(
                            t_387.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_387.live(), a_386);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kTestLessThanOrEqual) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kTestLessThanOrEqual)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kTestLessThanOrEqual) as usize),
                    &1,
                );
                let _gtest_ar_126 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_388, Message);
                        rt::temp!(t_390, AssertHelper);
                        Message::ctor(t_388.p());
                        let a_389 = t_388.live() as *const Message;
                        AssertHelper::ctor(
                            t_390.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_390.live(), a_389);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kTestGreaterThanOrEqual) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kTestGreaterThanOrEqual)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kTestGreaterThanOrEqual) as usize),
                    &1,
                );
                let _gtest_ar_127 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_391, Message);
                        rt::temp!(t_393, AssertHelper);
                        Message::ctor(t_391.p());
                        let a_392 = t_391.live() as *const Message;
                        AssertHelper::ctor(
                            t_393.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_393.live(), a_392);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kTestInstanceOf) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kTestInstanceOf)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kTestInstanceOf) as usize),
                    &1,
                );
                let _gtest_ar_128 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_394, Message);
                        rt::temp!(t_396, AssertHelper);
                        Message::ctor(t_394.p());
                        let a_395 = t_394.live() as *const Message;
                        AssertHelper::ctor(
                            t_396.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_396.live(), a_395);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kTestIn) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kTestIn)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kTestIn) as usize),
                    &1,
                );
                let _gtest_ar_129 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_397, Message);
                        rt::temp!(t_399, AssertHelper);
                        Message::ctor(t_397.p());
                        let a_398 = t_397.live() as *const Message;
                        AssertHelper::ctor(
                            t_399.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_399.live(), a_398);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kToName) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kToName)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kToName) as usize),
                    &1,
                );
                let _gtest_ar_130 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_400, Message);
                        rt::temp!(t_402, AssertHelper);
                        Message::ctor(t_400.p());
                        let a_401 = t_400.live() as *const Message;
                        AssertHelper::ctor(
                            t_402.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_402.live(), a_401);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kToNumber) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kToNumber)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kToNumber) as usize),
                    &1,
                );
                let _gtest_ar_131 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_403, Message);
                        rt::temp!(t_405, AssertHelper);
                        Message::ctor(t_403.p());
                        let a_404 = t_403.live() as *const Message;
                        AssertHelper::ctor(
                            t_405.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_405.live(), a_404);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kToNumeric) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kToNumeric)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kToNumeric) as usize),
                    &1,
                );
                let _gtest_ar_132 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_406, Message);
                        rt::temp!(t_408, AssertHelper);
                        Message::ctor(t_406.p());
                        let a_407 = t_406.live() as *const Message;
                        AssertHelper::ctor(
                            t_408.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_408.live(), a_407);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kToObject) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kToObject)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kToObject) as usize),
                    &1,
                );
                let _gtest_ar_133 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_409, Message);
                        rt::temp!(t_411, AssertHelper);
                        Message::ctor(t_409.p());
                        let a_410 = t_409.live() as *const Message;
                        AssertHelper::ctor(
                            t_411.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_411.live(), a_410);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kToString) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kToString)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kToString) as usize),
                    &1,
                );
                let _gtest_ar_134 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_412, Message);
                        rt::temp!(t_414, AssertHelper);
                        Message::ctor(t_412.p());
                        let a_413 = t_412.live() as *const Message;
                        AssertHelper::ctor(
                            t_414.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_414.live(), a_413);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kToBoolean) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kToBoolean)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kToBoolean) as usize),
                    &1,
                );
                let _gtest_ar_135 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_415, Message);
                        rt::temp!(t_417, AssertHelper);
                        Message::ctor(t_415.p());
                        let a_416 = t_415.live() as *const Message;
                        AssertHelper::ctor(
                            t_417.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_417.live(), a_416);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kCreateRegExpLiteral) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kCreateRegExpLiteral)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kCreateRegExpLiteral) as usize),
                    &1,
                );
                let _gtest_ar_136 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_418, Message);
                        rt::temp!(t_420, AssertHelper);
                        Message::ctor(t_418.p());
                        let a_419 = t_418.live() as *const Message;
                        AssertHelper::ctor(
                            t_420.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_420.live(), a_419);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kCreateArrayLiteral) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kCreateArrayLiteral)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kCreateArrayLiteral) as usize),
                    &1,
                );
                let _gtest_ar_137 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_421, Message);
                        rt::temp!(t_423, AssertHelper);
                        Message::ctor(t_421.p());
                        let a_422 = t_421.live() as *const Message;
                        AssertHelper::ctor(
                            t_423.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_423.live(), a_422);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kCreateArrayFromIterable) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kCreateArrayFromIterable)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kCreateArrayFromIterable) as usize),
                    &1,
                );
                let _gtest_ar_138 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_424, Message);
                        rt::temp!(t_426, AssertHelper);
                        Message::ctor(t_424.p());
                        let a_425 = t_424.live() as *const Message;
                        AssertHelper::ctor(
                            t_426.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_426.live(), a_425);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kCreateEmptyArrayLiteral) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kCreateEmptyArrayLiteral)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kCreateEmptyArrayLiteral) as usize),
                    &1,
                );
                let _gtest_ar_139 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_427, Message);
                        rt::temp!(t_429, AssertHelper);
                        Message::ctor(t_427.p());
                        let a_428 = t_427.live() as *const Message;
                        AssertHelper::ctor(
                            t_429.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_429.live(), a_428);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kCreateObjectLiteral) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kCreateObjectLiteral)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kCreateObjectLiteral) as usize),
                    &1,
                );
                let _gtest_ar_140 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_430, Message);
                        rt::temp!(t_432, AssertHelper);
                        Message::ctor(t_430.p());
                        let a_431 = t_430.live() as *const Message;
                        AssertHelper::ctor(
                            t_432.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_432.live(), a_431);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kCreateEmptyObjectLiteral) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kCreateEmptyObjectLiteral)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kCreateEmptyObjectLiteral) as usize),
                    &1,
                );
                let _gtest_ar_141 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_433, Message);
                        rt::temp!(t_435, AssertHelper);
                        Message::ctor(t_433.p());
                        let a_434 = t_433.live() as *const Message;
                        AssertHelper::ctor(
                            t_435.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_435.live(), a_434);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kCloneObject) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kCloneObject)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kCloneObject) as usize),
                    &1,
                );
                let _gtest_ar_142 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_436, Message);
                        rt::temp!(t_438, AssertHelper);
                        Message::ctor(t_436.p());
                        let a_437 = t_436.live() as *const Message;
                        AssertHelper::ctor(
                            t_438.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_438.live(), a_437);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kGetTemplateObject) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kGetTemplateObject)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kGetTemplateObject) as usize),
                    &1,
                );
                let _gtest_ar_143 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_439, Message);
                        rt::temp!(t_441, AssertHelper);
                        Message::ctor(t_439.p());
                        let a_440 = t_439.live() as *const Message;
                        AssertHelper::ctor(
                            t_441.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_441.live(), a_440);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kCreateClosure) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kCreateClosure)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kCreateClosure) as usize),
                    &1,
                );
                let _gtest_ar_144 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_442, Message);
                        rt::temp!(t_444, AssertHelper);
                        Message::ctor(t_442.p());
                        let a_443 = t_442.live() as *const Message;
                        AssertHelper::ctor(
                            t_444.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_444.live(), a_443);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kCreateBlockContext) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kCreateBlockContext)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kCreateBlockContext) as usize),
                    &1,
                );
                let _gtest_ar_145 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_445, Message);
                        rt::temp!(t_447, AssertHelper);
                        Message::ctor(t_445.p());
                        let a_446 = t_445.live() as *const Message;
                        AssertHelper::ctor(
                            t_447.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_447.live(), a_446);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kCreateCatchContext) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kCreateCatchContext)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kCreateCatchContext) as usize),
                    &1,
                );
                let _gtest_ar_146 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_448, Message);
                        rt::temp!(t_450, AssertHelper);
                        Message::ctor(t_448.p());
                        let a_449 = t_448.live() as *const Message;
                        AssertHelper::ctor(
                            t_450.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_450.live(), a_449);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kCreateFunctionContext) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kCreateFunctionContext)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kCreateFunctionContext) as usize),
                    &1,
                );
                let _gtest_ar_147 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_451, Message);
                        rt::temp!(t_453, AssertHelper);
                        Message::ctor(t_451.p());
                        let a_452 = t_451.live() as *const Message;
                        AssertHelper::ctor(
                            t_453.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_453.live(), a_452);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kCreateFunctionContextWithCells) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kCreateFunctionContextWithCells)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(
                        scorecard,
                        Bytecodes::ToByte(bytecode::kCreateFunctionContextWithCells) as usize,
                    ),
                    &1,
                );
                let _gtest_ar_148 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_454, Message);
                        rt::temp!(t_456, AssertHelper);
                        Message::ctor(t_454.p());
                        let a_455 = t_454.live() as *const Message;
                        AssertHelper::ctor(
                            t_456.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_456.live(), a_455);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kCreateEvalContext) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kCreateEvalContext)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kCreateEvalContext) as usize),
                    &1,
                );
                let _gtest_ar_149 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_457, Message);
                        rt::temp!(t_459, AssertHelper);
                        Message::ctor(t_457.p());
                        let a_458 = t_457.live() as *const Message;
                        AssertHelper::ctor(
                            t_459.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_459.live(), a_458);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kCreateWithContext) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kCreateWithContext)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kCreateWithContext) as usize),
                    &1,
                );
                let _gtest_ar_150 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_460, Message);
                        rt::temp!(t_462, AssertHelper);
                        Message::ctor(t_460.p());
                        let a_461 = t_460.live() as *const Message;
                        AssertHelper::ctor(
                            t_462.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_462.live(), a_461);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kCreateMappedArguments) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kCreateMappedArguments)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kCreateMappedArguments) as usize),
                    &1,
                );
                let _gtest_ar_151 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_463, Message);
                        rt::temp!(t_465, AssertHelper);
                        Message::ctor(t_463.p());
                        let a_464 = t_463.live() as *const Message;
                        AssertHelper::ctor(
                            t_465.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_465.live(), a_464);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kCreateUnmappedArguments) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kCreateUnmappedArguments)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kCreateUnmappedArguments) as usize),
                    &1,
                );
                let _gtest_ar_152 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_466, Message);
                        rt::temp!(t_468, AssertHelper);
                        Message::ctor(t_466.p());
                        let a_467 = t_466.live() as *const Message;
                        AssertHelper::ctor(
                            t_468.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_468.live(), a_467);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kCreateRestParameter) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kCreateRestParameter)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kCreateRestParameter) as usize),
                    &1,
                );
                let _gtest_ar_153 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_469, Message);
                        rt::temp!(t_471, AssertHelper);
                        Message::ctor(t_469.p());
                        let a_470 = t_469.live() as *const Message;
                        AssertHelper::ctor(
                            t_471.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_471.live(), a_470);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kJumpLoop) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kJumpLoop)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kJumpLoop) as usize),
                    &1,
                );
                let _gtest_ar_154 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_472, Message);
                        rt::temp!(t_474, AssertHelper);
                        Message::ctor(t_472.p());
                        let a_473 = t_472.live() as *const Message;
                        AssertHelper::ctor(
                            t_474.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_474.live(), a_473);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kJump) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kJump)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kJump) as usize),
                    &1,
                );
                let _gtest_ar_155 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_475, Message);
                        rt::temp!(t_477, AssertHelper);
                        Message::ctor(t_475.p());
                        let a_476 = t_475.live() as *const Message;
                        AssertHelper::ctor(
                            t_477.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_477.live(), a_476);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kJumpConstant) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kJumpConstant)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kJumpConstant) as usize),
                    &1,
                );
                let _gtest_ar_156 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_478, Message);
                        rt::temp!(t_480, AssertHelper);
                        Message::ctor(t_478.p());
                        let a_479 = t_478.live() as *const Message;
                        AssertHelper::ctor(
                            t_480.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_480.live(), a_479);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kJumpIfNullConstant) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kJumpIfNullConstant)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kJumpIfNullConstant) as usize),
                    &1,
                );
                let _gtest_ar_157 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_481, Message);
                        rt::temp!(t_483, AssertHelper);
                        Message::ctor(t_481.p());
                        let a_482 = t_481.live() as *const Message;
                        AssertHelper::ctor(
                            t_483.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_483.live(), a_482);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kJumpIfNotNullConstant) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kJumpIfNotNullConstant)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kJumpIfNotNullConstant) as usize),
                    &1,
                );
                let _gtest_ar_158 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_484, Message);
                        rt::temp!(t_486, AssertHelper);
                        Message::ctor(t_484.p());
                        let a_485 = t_484.live() as *const Message;
                        AssertHelper::ctor(
                            t_486.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_486.live(), a_485);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kJumpIfUndefinedConstant) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kJumpIfUndefinedConstant)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kJumpIfUndefinedConstant) as usize),
                    &1,
                );
                let _gtest_ar_159 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_487, Message);
                        rt::temp!(t_489, AssertHelper);
                        Message::ctor(t_487.p());
                        let a_488 = t_487.live() as *const Message;
                        AssertHelper::ctor(
                            t_489.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_489.live(), a_488);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kJumpIfNotUndefinedConstant) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kJumpIfNotUndefinedConstant)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kJumpIfNotUndefinedConstant) as usize),
                    &1,
                );
                let _gtest_ar_160 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_490, Message);
                        rt::temp!(t_492, AssertHelper);
                        Message::ctor(t_490.p());
                        let a_491 = t_490.live() as *const Message;
                        AssertHelper::ctor(
                            t_492.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_492.live(), a_491);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kJumpIfUndefinedOrNullConstant) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kJumpIfUndefinedOrNullConstant)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(
                        scorecard,
                        Bytecodes::ToByte(bytecode::kJumpIfUndefinedOrNullConstant) as usize,
                    ),
                    &1,
                );
                let _gtest_ar_161 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_493, Message);
                        rt::temp!(t_495, AssertHelper);
                        Message::ctor(t_493.p());
                        let a_494 = t_493.live() as *const Message;
                        AssertHelper::ctor(
                            t_495.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_495.live(), a_494);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kJumpIfTrueConstant) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kJumpIfTrueConstant)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kJumpIfTrueConstant) as usize),
                    &1,
                );
                let _gtest_ar_162 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_496, Message);
                        rt::temp!(t_498, AssertHelper);
                        Message::ctor(t_496.p());
                        let a_497 = t_496.live() as *const Message;
                        AssertHelper::ctor(
                            t_498.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_498.live(), a_497);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kJumpIfFalseConstant) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kJumpIfFalseConstant)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kJumpIfFalseConstant) as usize),
                    &1,
                );
                let _gtest_ar_163 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_499, Message);
                        rt::temp!(t_501, AssertHelper);
                        Message::ctor(t_499.p());
                        let a_500 = t_499.live() as *const Message;
                        AssertHelper::ctor(
                            t_501.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_501.live(), a_500);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kJumpIfJSReceiverConstant) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kJumpIfJSReceiverConstant)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kJumpIfJSReceiverConstant) as usize),
                    &1,
                );
                let _gtest_ar_164 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_502, Message);
                        rt::temp!(t_504, AssertHelper);
                        Message::ctor(t_502.p());
                        let a_503 = t_502.live() as *const Message;
                        AssertHelper::ctor(
                            t_504.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_504.live(), a_503);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kJumpIfForInDoneConstant) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kJumpIfForInDoneConstant)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kJumpIfForInDoneConstant) as usize),
                    &1,
                );
                let _gtest_ar_165 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_505, Message);
                        rt::temp!(t_507, AssertHelper);
                        Message::ctor(t_505.p());
                        let a_506 = t_505.live() as *const Message;
                        AssertHelper::ctor(
                            t_507.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_507.live(), a_506);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kJumpIfToBooleanTrueConstant) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kJumpIfToBooleanTrueConstant)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kJumpIfToBooleanTrueConstant) as usize),
                    &1,
                );
                let _gtest_ar_166 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_508, Message);
                        rt::temp!(t_510, AssertHelper);
                        Message::ctor(t_508.p());
                        let a_509 = t_508.live() as *const Message;
                        AssertHelper::ctor(
                            t_510.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_510.live(), a_509);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kJumpIfToBooleanFalseConstant) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kJumpIfToBooleanFalseConstant)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(
                        scorecard,
                        Bytecodes::ToByte(bytecode::kJumpIfToBooleanFalseConstant) as usize,
                    ),
                    &1,
                );
                let _gtest_ar_167 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_511, Message);
                        rt::temp!(t_513, AssertHelper);
                        Message::ctor(t_511.p());
                        let a_512 = t_511.live() as *const Message;
                        AssertHelper::ctor(
                            t_513.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_513.live(), a_512);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kJumpIfToBooleanTrue) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kJumpIfToBooleanTrue)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kJumpIfToBooleanTrue) as usize),
                    &1,
                );
                let _gtest_ar_168 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_514, Message);
                        rt::temp!(t_516, AssertHelper);
                        Message::ctor(t_514.p());
                        let a_515 = t_514.live() as *const Message;
                        AssertHelper::ctor(
                            t_516.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_516.live(), a_515);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kJumpIfToBooleanFalse) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kJumpIfToBooleanFalse)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kJumpIfToBooleanFalse) as usize),
                    &1,
                );
                let _gtest_ar_169 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_517, Message);
                        rt::temp!(t_519, AssertHelper);
                        Message::ctor(t_517.p());
                        let a_518 = t_517.live() as *const Message;
                        AssertHelper::ctor(
                            t_519.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_519.live(), a_518);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kJumpIfTrue) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kJumpIfTrue)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kJumpIfTrue) as usize),
                    &1,
                );
                let _gtest_ar_170 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_520, Message);
                        rt::temp!(t_522, AssertHelper);
                        Message::ctor(t_520.p());
                        let a_521 = t_520.live() as *const Message;
                        AssertHelper::ctor(
                            t_522.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_522.live(), a_521);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kJumpIfFalse) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kJumpIfFalse)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kJumpIfFalse) as usize),
                    &1,
                );
                let _gtest_ar_171 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_523, Message);
                        rt::temp!(t_525, AssertHelper);
                        Message::ctor(t_523.p());
                        let a_524 = t_523.live() as *const Message;
                        AssertHelper::ctor(
                            t_525.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_525.live(), a_524);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kJumpIfNull) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kJumpIfNull)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kJumpIfNull) as usize),
                    &1,
                );
                let _gtest_ar_172 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_526, Message);
                        rt::temp!(t_528, AssertHelper);
                        Message::ctor(t_526.p());
                        let a_527 = t_526.live() as *const Message;
                        AssertHelper::ctor(
                            t_528.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_528.live(), a_527);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kJumpIfNotNull) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kJumpIfNotNull)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kJumpIfNotNull) as usize),
                    &1,
                );
                let _gtest_ar_173 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_529, Message);
                        rt::temp!(t_531, AssertHelper);
                        Message::ctor(t_529.p());
                        let a_530 = t_529.live() as *const Message;
                        AssertHelper::ctor(
                            t_531.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_531.live(), a_530);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kJumpIfUndefined) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kJumpIfUndefined)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kJumpIfUndefined) as usize),
                    &1,
                );
                let _gtest_ar_174 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_532, Message);
                        rt::temp!(t_534, AssertHelper);
                        Message::ctor(t_532.p());
                        let a_533 = t_532.live() as *const Message;
                        AssertHelper::ctor(
                            t_534.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_534.live(), a_533);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kJumpIfNotUndefined) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kJumpIfNotUndefined)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kJumpIfNotUndefined) as usize),
                    &1,
                );
                let _gtest_ar_175 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_535, Message);
                        rt::temp!(t_537, AssertHelper);
                        Message::ctor(t_535.p());
                        let a_536 = t_535.live() as *const Message;
                        AssertHelper::ctor(
                            t_537.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_537.live(), a_536);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kJumpIfUndefinedOrNull) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kJumpIfUndefinedOrNull)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kJumpIfUndefinedOrNull) as usize),
                    &1,
                );
                let _gtest_ar_176 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_538, Message);
                        rt::temp!(t_540, AssertHelper);
                        Message::ctor(t_538.p());
                        let a_539 = t_538.live() as *const Message;
                        AssertHelper::ctor(
                            t_540.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_540.live(), a_539);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kJumpIfJSReceiver) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kJumpIfJSReceiver)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kJumpIfJSReceiver) as usize),
                    &1,
                );
                let _gtest_ar_177 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_541, Message);
                        rt::temp!(t_543, AssertHelper);
                        Message::ctor(t_541.p());
                        let a_542 = t_541.live() as *const Message;
                        AssertHelper::ctor(
                            t_543.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_543.live(), a_542);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kJumpIfForInDone) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kJumpIfForInDone)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kJumpIfForInDone) as usize),
                    &1,
                );
                let _gtest_ar_178 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_544, Message);
                        rt::temp!(t_546, AssertHelper);
                        Message::ctor(t_544.p());
                        let a_545 = t_544.live() as *const Message;
                        AssertHelper::ctor(
                            t_546.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_546.live(), a_545);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kSwitchOnSmiNoFeedback) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kSwitchOnSmiNoFeedback)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kSwitchOnSmiNoFeedback) as usize),
                    &1,
                );
                let _gtest_ar_179 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_547, Message);
                        rt::temp!(t_549, AssertHelper);
                        Message::ctor(t_547.p());
                        let a_548 = t_547.live() as *const Message;
                        AssertHelper::ctor(
                            t_549.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_549.live(), a_548);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kForInEnumerate) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kForInEnumerate)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kForInEnumerate) as usize),
                    &1,
                );
                let _gtest_ar_180 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_550, Message);
                        rt::temp!(t_552, AssertHelper);
                        Message::ctor(t_550.p());
                        let a_551 = t_550.live() as *const Message;
                        AssertHelper::ctor(
                            t_552.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_552.live(), a_551);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kForInPrepare) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kForInPrepare)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kForInPrepare) as usize),
                    &1,
                );
                let _gtest_ar_181 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_553, Message);
                        rt::temp!(t_555, AssertHelper);
                        Message::ctor(t_553.p());
                        let a_554 = t_553.live() as *const Message;
                        AssertHelper::ctor(
                            t_555.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_555.live(), a_554);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kForInNext) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kForInNext)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kForInNext) as usize),
                    &1,
                );
                let _gtest_ar_182 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_556, Message);
                        rt::temp!(t_558, AssertHelper);
                        Message::ctor(t_556.p());
                        let a_557 = t_556.live() as *const Message;
                        AssertHelper::ctor(
                            t_558.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_558.live(), a_557);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kForInStep) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kForInStep)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kForInStep) as usize),
                    &1,
                );
                let _gtest_ar_183 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_559, Message);
                        rt::temp!(t_561, AssertHelper);
                        Message::ctor(t_559.p());
                        let a_560 = t_559.live() as *const Message;
                        AssertHelper::ctor(
                            t_561.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_561.live(), a_560);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kForOfNext) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kForOfNext)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kForOfNext) as usize),
                    &1,
                );
                let _gtest_ar_184 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_562, Message);
                        rt::temp!(t_564, AssertHelper);
                        Message::ctor(t_562.p());
                        let a_563 = t_562.live() as *const Message;
                        AssertHelper::ctor(
                            t_564.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_564.live(), a_563);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kSetPendingMessage) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kSetPendingMessage)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kSetPendingMessage) as usize),
                    &1,
                );
                let _gtest_ar_185 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_565, Message);
                        rt::temp!(t_567, AssertHelper);
                        Message::ctor(t_565.p());
                        let a_566 = t_565.live() as *const Message;
                        AssertHelper::ctor(
                            t_567.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_567.live(), a_566);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kThrow) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kThrow)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kThrow) as usize),
                    &1,
                );
                let _gtest_ar_186 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_568, Message);
                        rt::temp!(t_570, AssertHelper);
                        Message::ctor(t_568.p());
                        let a_569 = t_568.live() as *const Message;
                        AssertHelper::ctor(
                            t_570.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_570.live(), a_569);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kReThrow) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kReThrow)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kReThrow) as usize),
                    &1,
                );
                let _gtest_ar_187 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_571, Message);
                        rt::temp!(t_573, AssertHelper);
                        Message::ctor(t_571.p());
                        let a_572 = t_571.live() as *const Message;
                        AssertHelper::ctor(
                            t_573.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_573.live(), a_572);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kReturn) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kReturn)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kReturn) as usize),
                    &1,
                );
                let _gtest_ar_188 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_574, Message);
                        rt::temp!(t_576, AssertHelper);
                        Message::ctor(t_574.p());
                        let a_575 = t_574.live() as *const Message;
                        AssertHelper::ctor(
                            t_576.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_576.live(), a_575);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kThrowReferenceErrorIfTdzHole) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kThrowReferenceErrorIfTdzHole)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(
                        scorecard,
                        Bytecodes::ToByte(bytecode::kThrowReferenceErrorIfTdzHole) as usize,
                    ),
                    &1,
                );
                let _gtest_ar_189 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_577, Message);
                        rt::temp!(t_579, AssertHelper);
                        Message::ctor(t_577.p());
                        let a_578 = t_577.live() as *const Message;
                        AssertHelper::ctor(
                            t_579.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_579.live(), a_578);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kThrowSuperNotCalledIfTdzHole) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kThrowSuperNotCalledIfTdzHole)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(
                        scorecard,
                        Bytecodes::ToByte(bytecode::kThrowSuperNotCalledIfTdzHole) as usize,
                    ),
                    &1,
                );
                let _gtest_ar_190 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_580, Message);
                        rt::temp!(t_582, AssertHelper);
                        Message::ctor(t_580.p());
                        let a_581 = t_580.live() as *const Message;
                        AssertHelper::ctor(
                            t_582.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_582.live(), a_581);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kThrowSuperAlreadyCalledIfNotTdzHole) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kThrowSuperAlreadyCalledIfNotTdzHole)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(
                        scorecard,
                        Bytecodes::ToByte(bytecode::kThrowSuperAlreadyCalledIfNotTdzHole) as usize,
                    ),
                    &1,
                );
                let _gtest_ar_191 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_583, Message);
                        rt::temp!(t_585, AssertHelper);
                        Message::ctor(t_583.p());
                        let a_584 = t_583.live() as *const Message;
                        AssertHelper::ctor(
                            t_585.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_585.live(), a_584);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kThrowIfNotSuperConstructor) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kThrowIfNotSuperConstructor)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kThrowIfNotSuperConstructor) as usize),
                    &1,
                );
                let _gtest_ar_192 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_586, Message);
                        rt::temp!(t_588, AssertHelper);
                        Message::ctor(t_586.p());
                        let a_587 = t_586.live() as *const Message;
                        AssertHelper::ctor(
                            t_588.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_588.live(), a_587);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kSwitchOnGeneratorState) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kSwitchOnGeneratorState)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kSwitchOnGeneratorState) as usize),
                    &1,
                );
                let _gtest_ar_193 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_589, Message);
                        rt::temp!(t_591, AssertHelper);
                        Message::ctor(t_589.p());
                        let a_590 = t_589.live() as *const Message;
                        AssertHelper::ctor(
                            t_591.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_591.live(), a_590);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kSuspendGenerator) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kSuspendGenerator)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kSuspendGenerator) as usize),
                    &1,
                );
                let _gtest_ar_194 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_592, Message);
                        rt::temp!(t_594, AssertHelper);
                        Message::ctor(t_592.p());
                        let a_593 = t_592.live() as *const Message;
                        AssertHelper::ctor(
                            t_594.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_594.live(), a_593);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kResumeGenerator) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kResumeGenerator)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kResumeGenerator) as usize),
                    &1,
                );
                let _gtest_ar_195 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_595, Message);
                        rt::temp!(t_597, AssertHelper);
                        Message::ctor(t_595.p());
                        let a_596 = t_595.live() as *const Message;
                        AssertHelper::ctor(
                            t_597.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_597.live(), a_596);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kGetIterator) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kGetIterator)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kGetIterator) as usize),
                    &1,
                );
                let _gtest_ar_196 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_598, Message);
                        rt::temp!(t_600, AssertHelper);
                        Message::ctor(t_598.p());
                        let a_599 = t_598.live() as *const Message;
                        AssertHelper::ctor(
                            t_600.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_600.live(), a_599);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kArrayDestructure) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kArrayDestructure)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kArrayDestructure) as usize),
                    &1,
                );
                let _gtest_ar_197 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_601, Message);
                        rt::temp!(t_603, AssertHelper);
                        Message::ctor(t_601.p());
                        let a_602 = t_601.live() as *const Message;
                        AssertHelper::ctor(
                            t_603.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_603.live(), a_602);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kDebugger) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kDebugger)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kDebugger) as usize),
                    &1,
                );
                let _gtest_ar_198 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_604, Message);
                        rt::temp!(t_606, AssertHelper);
                        Message::ctor(t_604.p());
                        let a_605 = t_604.live() as *const Message;
                        AssertHelper::ctor(
                            t_606.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_606.live(), a_605);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kIncBlockCounter) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kIncBlockCounter)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kIncBlockCounter) as usize),
                    &1,
                );
                let _gtest_ar_199 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_607, Message);
                        rt::temp!(t_609, AssertHelper);
                        Message::ctor(t_607.p());
                        let a_608 = t_607.live() as *const Message;
                        AssertHelper::ctor(
                            t_609.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_609.live(), a_608);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kAbort) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kAbort)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kAbort) as usize),
                    &1,
                );
                let _gtest_ar_200 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_610, Message);
                        rt::temp!(t_612, AssertHelper);
                        Message::ctor(t_610.p());
                        let a_611 = t_610.live() as *const Message;
                        AssertHelper::ctor(
                            t_612.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_612.live(), a_611);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kStar15) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kStar15)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kStar15) as usize),
                    &1,
                );
                let _gtest_ar_201 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_613, Message);
                        rt::temp!(t_615, AssertHelper);
                        Message::ctor(t_613.p());
                        let a_614 = t_613.live() as *const Message;
                        AssertHelper::ctor(
                            t_615.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_615.live(), a_614);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kStar14) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kStar14)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kStar14) as usize),
                    &1,
                );
                let _gtest_ar_202 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_616, Message);
                        rt::temp!(t_618, AssertHelper);
                        Message::ctor(t_616.p());
                        let a_617 = t_616.live() as *const Message;
                        AssertHelper::ctor(
                            t_618.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_618.live(), a_617);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kStar13) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kStar13)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kStar13) as usize),
                    &1,
                );
                let _gtest_ar_203 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_619, Message);
                        rt::temp!(t_621, AssertHelper);
                        Message::ctor(t_619.p());
                        let a_620 = t_619.live() as *const Message;
                        AssertHelper::ctor(
                            t_621.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_621.live(), a_620);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kStar12) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kStar12)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kStar12) as usize),
                    &1,
                );
                let _gtest_ar_204 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_622, Message);
                        rt::temp!(t_624, AssertHelper);
                        Message::ctor(t_622.p());
                        let a_623 = t_622.live() as *const Message;
                        AssertHelper::ctor(
                            t_624.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_624.live(), a_623);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kStar11) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kStar11)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kStar11) as usize),
                    &1,
                );
                let _gtest_ar_205 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_625, Message);
                        rt::temp!(t_627, AssertHelper);
                        Message::ctor(t_625.p());
                        let a_626 = t_625.live() as *const Message;
                        AssertHelper::ctor(
                            t_627.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_627.live(), a_626);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kStar10) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kStar10)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kStar10) as usize),
                    &1,
                );
                let _gtest_ar_206 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_628, Message);
                        rt::temp!(t_630, AssertHelper);
                        Message::ctor(t_628.p());
                        let a_629 = t_628.live() as *const Message;
                        AssertHelper::ctor(
                            t_630.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_630.live(), a_629);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kStar9) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kStar9)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kStar9) as usize),
                    &1,
                );
                let _gtest_ar_207 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_631, Message);
                        rt::temp!(t_633, AssertHelper);
                        Message::ctor(t_631.p());
                        let a_632 = t_631.live() as *const Message;
                        AssertHelper::ctor(
                            t_633.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_633.live(), a_632);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kStar8) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kStar8)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kStar8) as usize),
                    &1,
                );
                let _gtest_ar_208 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_634, Message);
                        rt::temp!(t_636, AssertHelper);
                        Message::ctor(t_634.p());
                        let a_635 = t_634.live() as *const Message;
                        AssertHelper::ctor(
                            t_636.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_636.live(), a_635);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kStar7) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kStar7)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kStar7) as usize),
                    &1,
                );
                let _gtest_ar_209 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_637, Message);
                        rt::temp!(t_639, AssertHelper);
                        Message::ctor(t_637.p());
                        let a_638 = t_637.live() as *const Message;
                        AssertHelper::ctor(
                            t_639.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_639.live(), a_638);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kStar6) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kStar6)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kStar6) as usize),
                    &1,
                );
                let _gtest_ar_210 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_640, Message);
                        rt::temp!(t_642, AssertHelper);
                        Message::ctor(t_640.p());
                        let a_641 = t_640.live() as *const Message;
                        AssertHelper::ctor(
                            t_642.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_642.live(), a_641);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kStar5) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kStar5)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kStar5) as usize),
                    &1,
                );
                let _gtest_ar_211 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_643, Message);
                        rt::temp!(t_645, AssertHelper);
                        Message::ctor(t_643.p());
                        let a_644 = t_643.live() as *const Message;
                        AssertHelper::ctor(
                            t_645.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_645.live(), a_644);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kStar4) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kStar4)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kStar4) as usize),
                    &1,
                );
                let _gtest_ar_212 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_646, Message);
                        rt::temp!(t_648, AssertHelper);
                        Message::ctor(t_646.p());
                        let a_647 = t_646.live() as *const Message;
                        AssertHelper::ctor(
                            t_648.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_648.live(), a_647);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kStar3) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kStar3)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kStar3) as usize),
                    &1,
                );
                let _gtest_ar_213 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_649, Message);
                        rt::temp!(t_651, AssertHelper);
                        Message::ctor(t_649.p());
                        let a_650 = t_649.live() as *const Message;
                        AssertHelper::ctor(
                            t_651.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_651.live(), a_650);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kStar2) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kStar2)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kStar2) as usize),
                    &1,
                );
                let _gtest_ar_214 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_652, Message);
                        rt::temp!(t_654, AssertHelper);
                        Message::ctor(t_652.p());
                        let a_653 = t_652.live() as *const Message;
                        AssertHelper::ctor(
                            t_654.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_654.live(), a_653);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kStar1) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kStar1)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kStar1) as usize),
                    &1,
                );
                let _gtest_ar_215 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_655, Message);
                        rt::temp!(t_657, AssertHelper);
                        Message::ctor(t_655.p());
                        let a_656 = t_655.live() as *const Message;
                        AssertHelper::ctor(
                            t_657.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_657.live(), a_656);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kStar0) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kStar0)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kStar0) as usize),
                    &1,
                );
                let _gtest_ar_216 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_658, Message);
                        rt::temp!(t_660, AssertHelper);
                        Message::ctor(t_658.p());
                        let a_659 = t_658.live() as *const Message;
                        AssertHelper::ctor(
                            t_660.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_660.live(), a_659);
                    }
                }
            }
        }
        if !Bytecodes::IsDebugBreak(bytecode::kIllegal) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_i32_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kIllegal)]".as_ptr(),
                    c"1".as_ptr(),
                    vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kIllegal) as usize),
                    &1,
                );
                let _gtest_ar_217 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_661, Message);
                        rt::temp!(t_663, AssertHelper);
                        Message::ctor(t_661.p());
                        let a_662 = t_661.live() as *const Message;
                        AssertHelper::ctor(
                            t_663.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_663.live(), a_662);
                    }
                }
            }
        }
    }
}

pub static BytecodeArrayBuilderTest_AllBytecodesGenerated_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BytecodeArrayBuilderTest_AllBytecodesGenerated_Test_test_info_() {
    *BytecodeArrayBuilderTest_AllBytecodesGenerated_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3d8c);
        string::ctor_0(t_1.p(), c"BytecodeArrayBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AllBytecodesGenerated".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    35,
                );
                t_2.live()
            },
            GetTypeId_BytecodeArrayBuilderTest(),
            SuiteApiResolver::<BytecodeArrayBuilderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                35,
            ),
            SuiteApiResolver::<BytecodeArrayBuilderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                35,
            ),
            unique_ptr_3d8c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BytecodeArrayBuilderTest_AllBytecodesGenerated_Test>>(
                    TestFactoryImpl::<BytecodeArrayBuilderTest_AllBytecodesGenerated_Test>::internal_new_0840f(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeArrayBuilderTest_AllBytecodesGenerated_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BytecodeArrayBuilderTest::dtor(this as *mut BytecodeArrayBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayBuilderTest_FrameSizesLookGood_Test {
    pub base: BytecodeArrayBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayBuilderTest_FrameSizesLookGood_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeArrayBuilderTest_FrameSizesLookGood_Test),
    pub delete: unsafe fn(*mut BytecodeArrayBuilderTest_FrameSizesLookGood_Test),
    pub SetUp: unsafe fn(*mut BytecodeArrayBuilderTest_FrameSizesLookGood_Test),
    pub TearDown: unsafe fn(*mut BytecodeArrayBuilderTest_FrameSizesLookGood_Test),
    pub TestBody: unsafe fn(*mut BytecodeArrayBuilderTest_FrameSizesLookGood_Test),
    pub Setup:
        unsafe fn(*mut BytecodeArrayBuilderTest_FrameSizesLookGood_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeArrayBuilderTest_FrameSizesLookGood_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeArrayBuilderTest_FrameSizesLookGood_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeArrayBuilderTest_FrameSizesLookGood_Test_vtable {
        destroy: BytecodeArrayBuilderTest_FrameSizesLookGood_Test::dtor,
        delete: |p0| unsafe {
            BytecodeArrayBuilderTest_FrameSizesLookGood_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BytecodeArrayBuilderTest_FrameSizesLookGood_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BytecodeArrayBuilderTest_FrameSizesLookGood_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BytecodeArrayBuilderTest::ctor(this as *mut BytecodeArrayBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const BytecodeArrayBuilderTest_FrameSizesLookGood_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        for locals in 0..5i32 {
            for temps in 0..3i32 {
                rt::local!(builder, BytecodeArrayBuilder);
                BytecodeArrayBuilder::ctor(
                    builder,
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                    1,
                    locals,
                    std::ptr::null_mut::<FeedbackVectorSpec>(),
                    SourcePositionTableBuilder::RECORD_SOURCE_POSITIONS,
                );
                let _builder = rt::guard(builder);
                let allocator = BytecodeArrayBuilder::register_allocator(builder);
                for i in 0..locals {
                    BytecodeArrayBuilder::LoadLiteral_Tagged_Smi(builder, Smi::zero());
                    BytecodeArrayBuilder::StoreAccumulatorInRegister(builder, Register::new(i));
                }
                for _ in 0..temps {
                    let temp = BytecodeRegisterAllocator::NewRegister(allocator);
                    BytecodeArrayBuilder::LoadLiteral_Tagged_Smi(builder, Smi::zero());
                    BytecodeArrayBuilder::StoreAccumulatorInRegister(builder, temp);
                    // Ensure temporaries are used so not optimized away by the
                    // register optimizer.
                    BytecodeArrayBuilder::StoreAccumulatorInRegister(BytecodeArrayBuilder::ToName(builder), temp);
                }
                BytecodeArrayBuilder::Return(builder);
                let the_array = DirectHandle::<BytecodeArray>::internal_new_T_674_f08ef(
                    BytecodeArrayBuilder::ToBytecodeArray_Isolate(
                        builder,
                        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                            WithDefaultPlatformMixin<Test>,
                            0,
                        >(
                            this as *const WithInternalIsolateMixin<
                                WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            >,
                        ),
                    ),
                );
                let total_registers = locals.wrapping_add(temps);
                let _cmp = base_CmpEQImpl_T_T_424_52daf(
                    BytecodeArray::frame_size(the_array.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    total_registers.wrapping_mul(kSystemPointerSize),
                );
                rt::check!(_cmp, V8_Fatal, c"the_array->frame_size() == total_registers * kSystemPointerSize");
            }
        }
    }
}

pub static BytecodeArrayBuilderTest_FrameSizesLookGood_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BytecodeArrayBuilderTest_FrameSizesLookGood_Test_test_info_() {
    *BytecodeArrayBuilderTest_FrameSizesLookGood_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_52a0);
        string::ctor_0(t_1.p(), c"BytecodeArrayBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FrameSizesLookGood".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    634,
                );
                t_2.live()
            },
            GetTypeId_BytecodeArrayBuilderTest(),
            SuiteApiResolver::<BytecodeArrayBuilderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                634,
            ),
            SuiteApiResolver::<BytecodeArrayBuilderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                634,
            ),
            unique_ptr_52a0::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BytecodeArrayBuilderTest_FrameSizesLookGood_Test>>(
                    TestFactoryImpl::<BytecodeArrayBuilderTest_FrameSizesLookGood_Test>::internal_new_b6d3d(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeArrayBuilderTest_FrameSizesLookGood_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BytecodeArrayBuilderTest::dtor(this as *mut BytecodeArrayBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayBuilderTest_RegisterValues_Test {
    pub base: BytecodeArrayBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayBuilderTest_RegisterValues_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeArrayBuilderTest_RegisterValues_Test),
    pub delete: unsafe fn(*mut BytecodeArrayBuilderTest_RegisterValues_Test),
    pub SetUp: unsafe fn(*mut BytecodeArrayBuilderTest_RegisterValues_Test),
    pub TearDown: unsafe fn(*mut BytecodeArrayBuilderTest_RegisterValues_Test),
    pub TestBody: unsafe fn(*mut BytecodeArrayBuilderTest_RegisterValues_Test),
    pub Setup: unsafe fn(*mut BytecodeArrayBuilderTest_RegisterValues_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeArrayBuilderTest_RegisterValues_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeArrayBuilderTest_RegisterValues_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeArrayBuilderTest_RegisterValues_Test_vtable {
        destroy: BytecodeArrayBuilderTest_RegisterValues_Test::dtor,
        delete: |p0| unsafe {
            BytecodeArrayBuilderTest_RegisterValues_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BytecodeArrayBuilderTest_RegisterValues_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BytecodeArrayBuilderTest_RegisterValues_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BytecodeArrayBuilderTest::ctor(this as *mut BytecodeArrayBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const BytecodeArrayBuilderTest_RegisterValues_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let index: i32 = 1;
        let the_register = Register::new(index);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(the_register.index(), index);
        rt::check!(_cmp, V8_Fatal, c"the_register.index() == index");
        let actual_operand = the_register.ToOperand();
        let actual_index = Register::FromOperand(actual_operand).index();
        let _cmp = base_CmpEQImpl_T_T_424_52daf(actual_index, index);
        rt::check!(_cmp, V8_Fatal, c"actual_index == index");
    }
}

pub static BytecodeArrayBuilderTest_RegisterValues_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BytecodeArrayBuilderTest_RegisterValues_Test_test_info_() {
    *BytecodeArrayBuilderTest_RegisterValues_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0436);
        string::ctor_0(t_1.p(), c"BytecodeArrayBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RegisterValues".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    661,
                );
                t_2.live()
            },
            GetTypeId_BytecodeArrayBuilderTest(),
            SuiteApiResolver::<BytecodeArrayBuilderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                661,
            ),
            SuiteApiResolver::<BytecodeArrayBuilderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                661,
            ),
            unique_ptr_0436::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BytecodeArrayBuilderTest_RegisterValues_Test>>(
                    TestFactoryImpl::<BytecodeArrayBuilderTest_RegisterValues_Test>::internal_new_f77a9(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeArrayBuilderTest_RegisterValues_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BytecodeArrayBuilderTest::dtor(this as *mut BytecodeArrayBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayBuilderTest_Parameters_Test {
    pub base: BytecodeArrayBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayBuilderTest_Parameters_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeArrayBuilderTest_Parameters_Test),
    pub delete: unsafe fn(*mut BytecodeArrayBuilderTest_Parameters_Test),
    pub SetUp: unsafe fn(*mut BytecodeArrayBuilderTest_Parameters_Test),
    pub TearDown: unsafe fn(*mut BytecodeArrayBuilderTest_Parameters_Test),
    pub TestBody: unsafe fn(*mut BytecodeArrayBuilderTest_Parameters_Test),
    pub Setup: unsafe fn(*mut BytecodeArrayBuilderTest_Parameters_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeArrayBuilderTest_Parameters_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeArrayBuilderTest_Parameters_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeArrayBuilderTest_Parameters_Test_vtable {
        destroy: BytecodeArrayBuilderTest_Parameters_Test::dtor,
        delete: |p0| unsafe {
            BytecodeArrayBuilderTest_Parameters_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BytecodeArrayBuilderTest_Parameters_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BytecodeArrayBuilderTest_Parameters_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BytecodeArrayBuilderTest::ctor(this as *mut BytecodeArrayBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const BytecodeArrayBuilderTest_Parameters_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(builder, BytecodeArrayBuilder);
        BytecodeArrayBuilder::ctor(
            builder,
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            10,
            0,
            std::ptr::null_mut::<FeedbackVectorSpec>(),
            SourcePositionTableBuilder::RECORD_SOURCE_POSITIONS,
        );
        let _builder = rt::guard(builder);
        let receiver = BytecodeArrayBuilder::Receiver(builder);
        let param8 = BytecodeArrayBuilder::Parameter(builder, 8);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(receiver.index().wrapping_sub(param8.index()), 9);
        rt::check!(_cmp, V8_Fatal, c"receiver.index() - param8.index() == 9");
    }
}

pub static BytecodeArrayBuilderTest_Parameters_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BytecodeArrayBuilderTest_Parameters_Test_test_info_() {
    *BytecodeArrayBuilderTest_Parameters_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_feb3);
            string::ctor_0(t_1.p(), c"BytecodeArrayBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"Parameters".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        672,
                    );
                    t_2.live()
                },
                GetTypeId_BytecodeArrayBuilderTest(),
                SuiteApiResolver::<BytecodeArrayBuilderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                    672,
                ),
                SuiteApiResolver::<BytecodeArrayBuilderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                    672,
                ),
                unique_ptr_feb3::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<BytecodeArrayBuilderTest_Parameters_Test>>(
                        TestFactoryImpl::<BytecodeArrayBuilderTest_Parameters_Test>::internal_new_54ecf(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl BytecodeArrayBuilderTest_Parameters_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BytecodeArrayBuilderTest::dtor(this as *mut BytecodeArrayBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayBuilderTest_Constants_Test {
    pub base: BytecodeArrayBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayBuilderTest_Constants_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeArrayBuilderTest_Constants_Test),
    pub delete: unsafe fn(*mut BytecodeArrayBuilderTest_Constants_Test),
    pub SetUp: unsafe fn(*mut BytecodeArrayBuilderTest_Constants_Test),
    pub TearDown: unsafe fn(*mut BytecodeArrayBuilderTest_Constants_Test),
    pub TestBody: unsafe fn(*mut BytecodeArrayBuilderTest_Constants_Test),
    pub Setup: unsafe fn(*mut BytecodeArrayBuilderTest_Constants_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeArrayBuilderTest_Constants_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeArrayBuilderTest_Constants_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeArrayBuilderTest_Constants_Test_vtable {
        destroy: BytecodeArrayBuilderTest_Constants_Test::dtor,
        delete: |p0| unsafe {
            BytecodeArrayBuilderTest_Constants_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BytecodeArrayBuilderTest_Constants_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BytecodeArrayBuilderTest_Constants_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BytecodeArrayBuilderTest::ctor(this as *mut BytecodeArrayBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const BytecodeArrayBuilderTest_Constants_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(builder, BytecodeArrayBuilder);
        BytecodeArrayBuilder::ctor(
            builder,
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            1,
            0,
            std::ptr::null_mut::<FeedbackVectorSpec>(),
            SourcePositionTableBuilder::RECORD_SOURCE_POSITIONS,
        );
        let _builder = rt::guard(builder);
        rt::local!(ast_factory, AstValueFactory);
        AstValueFactory::ctor(
            ast_factory,
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            Isolate::ast_string_constants(WithInternalIsolateMixin::<
                WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            >::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
            )),
            HashSeed::new_Isolate_ptr(WithInternalIsolateMixin::<
                WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            >::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
            )),
        );
        let _ast_factory = rt::guard(ast_factory);
        let heap_num_1: f64 = 3.14;
        let heap_num_2: f64 = 5.2;
        let nan: f64 = f64::NAN;
        let string = AstValueFactory::GetOneByteString(ast_factory, c"foo".as_ptr());
        let string_copy = AstValueFactory::GetOneByteString(ast_factory, c"foo".as_ptr());
        BytecodeArrayBuilder::Return(BytecodeArrayBuilder::LoadLiteral(
            BytecodeArrayBuilder::LoadLiteral(
                BytecodeArrayBuilder::LoadLiteral_AstRawString_ptr(
                    BytecodeArrayBuilder::LoadLiteral(
                        BytecodeArrayBuilder::LoadLiteral(
                            BytecodeArrayBuilder::LoadLiteral(
                                BytecodeArrayBuilder::LoadLiteral_AstRawString_ptr(
                                    BytecodeArrayBuilder::LoadLiteral(
                                        BytecodeArrayBuilder::LoadLiteral(builder, heap_num_1),
                                        heap_num_2,
                                    ),
                                    string,
                                ),
                                heap_num_1,
                            ),
                            heap_num_1,
                        ),
                        nan,
                    ),
                    string_copy,
                ),
                heap_num_2,
            ),
            nan,
        ));
        AstValueFactory::Internalize_Isolate(
            ast_factory,
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                WithDefaultPlatformMixin<Test>,
                0,
            >(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
            ),
        );
        let array =
            DirectHandle::<BytecodeArray>::internal_new_T_674_f08ef(BytecodeArrayBuilder::ToBytecodeArray_Isolate(
                builder,
                WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(
                    this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            ));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"4u".as_ptr(),
                c"array->constant_pool()->length().value()".as_ptr(),
                &4,
                StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut TrustedFixedArrayBase::length(
                    BytecodeArray::constant_pool(array.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow()
                        as *const TrustedFixedArrayBase,
                )),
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
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                        705,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static BytecodeArrayBuilderTest_Constants_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BytecodeArrayBuilderTest_Constants_Test_test_info_() {
    *BytecodeArrayBuilderTest_Constants_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_079e);
            string::ctor_0(t_1.p(), c"BytecodeArrayBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"Constants".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        680,
                    );
                    t_2.live()
                },
                GetTypeId_BytecodeArrayBuilderTest(),
                SuiteApiResolver::<BytecodeArrayBuilderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                    680,
                ),
                SuiteApiResolver::<BytecodeArrayBuilderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                    680,
                ),
                unique_ptr_079e::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<BytecodeArrayBuilderTest_Constants_Test>>(
                        TestFactoryImpl::<BytecodeArrayBuilderTest_Constants_Test>::internal_new_69c2d(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl BytecodeArrayBuilderTest_Constants_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BytecodeArrayBuilderTest::dtor(this as *mut BytecodeArrayBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayBuilderTest_ForwardJumps_Test {
    pub base: BytecodeArrayBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayBuilderTest_ForwardJumps_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeArrayBuilderTest_ForwardJumps_Test),
    pub delete: unsafe fn(*mut BytecodeArrayBuilderTest_ForwardJumps_Test),
    pub SetUp: unsafe fn(*mut BytecodeArrayBuilderTest_ForwardJumps_Test),
    pub TearDown: unsafe fn(*mut BytecodeArrayBuilderTest_ForwardJumps_Test),
    pub TestBody: unsafe fn(*mut BytecodeArrayBuilderTest_ForwardJumps_Test),
    pub Setup: unsafe fn(*mut BytecodeArrayBuilderTest_ForwardJumps_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeArrayBuilderTest_ForwardJumps_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeArrayBuilderTest_ForwardJumps_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeArrayBuilderTest_ForwardJumps_Test_vtable {
        destroy: BytecodeArrayBuilderTest_ForwardJumps_Test::dtor,
        delete: |p0| unsafe {
            BytecodeArrayBuilderTest_ForwardJumps_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BytecodeArrayBuilderTest_ForwardJumps_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BytecodeArrayBuilderTest_ForwardJumps_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BytecodeArrayBuilderTest::ctor(this as *mut BytecodeArrayBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const BytecodeArrayBuilderTest_ForwardJumps_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(builder, BytecodeArrayBuilder);
        BytecodeArrayBuilder::ctor(
            builder,
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            1,
            1,
            std::ptr::null_mut::<FeedbackVectorSpec>(),
            SourcePositionTableBuilder::RECORD_SOURCE_POSITIONS,
        );
        let _builder = rt::guard(builder);
        let reg = Register::new(0);
        let mut far0 = BytecodeLabel::new();
        let mut far1 = BytecodeLabel::new();
        let mut far2 = BytecodeLabel::new();
        let mut far3 = BytecodeLabel::new();
        let mut far4 = BytecodeLabel::new();
        let mut near0 = BytecodeLabel::new();
        let mut near1 = BytecodeLabel::new();
        let mut near2 = BytecodeLabel::new();
        let mut near3 = BytecodeLabel::new();
        let mut near4 = BytecodeLabel::new();
        let mut after_jump_near0 = BytecodeLabel::new();
        let mut after_jump_far0 = BytecodeLabel::new();
        BytecodeArrayBuilder::JumpIfFalse(BytecodeArrayBuilder::BinaryOperation(BytecodeArrayBuilder::JumpIfTrue(BytecodeArrayBuilder::BinaryOperation(BytecodeArrayBuilder::JumpIfFalse(BytecodeArrayBuilder::CompareOperation(BytecodeArrayBuilder::JumpIfTrue(BytecodeArrayBuilder::CompareOperation(BytecodeArrayBuilder::Bind(BytecodeArrayBuilder::Jump(BytecodeArrayBuilder::JumpIfNull(BytecodeArrayBuilder::Bind(BytecodeArrayBuilder::Bind(BytecodeArrayBuilder::Bind(BytecodeArrayBuilder::Bind(BytecodeArrayBuilder::Bind(BytecodeArrayBuilder::JumpIfFalse(BytecodeArrayBuilder::BinaryOperation(BytecodeArrayBuilder::JumpIfTrue(BytecodeArrayBuilder::BinaryOperation(BytecodeArrayBuilder::JumpIfFalse(BytecodeArrayBuilder::CompareOperation(BytecodeArrayBuilder::JumpIfTrue(BytecodeArrayBuilder::CompareOperation(BytecodeArrayBuilder::Bind(BytecodeArrayBuilder::Jump(BytecodeArrayBuilder::JumpIfNull(builder, &raw mut after_jump_near0), &raw mut near0), &raw mut after_jump_near0), Token::kEq, reg, kFeedbackIsEmbedded), bytecode_array_builder_to_boolean_mode::kAlreadyBoolean, &raw mut near1), Token::kEq, reg, kFeedbackIsEmbedded), bytecode_array_builder_to_boolean_mode::kAlreadyBoolean, &raw mut near2), Token::kAdd, reg, kFeedbackIsEmbedded), bytecode_array_builder_to_boolean_mode::kConvertToBoolean, &raw mut near3), Token::kAdd, reg, kFeedbackIsEmbedded), bytecode_array_builder_to_boolean_mode::kConvertToBoolean, &raw mut near4), &raw mut near0), &raw mut near1), &raw mut near2), &raw mut near3), &raw mut near4), &raw mut after_jump_far0), &raw mut far0), &raw mut after_jump_far0), Token::kEq, reg, kFeedbackIsEmbedded), bytecode_array_builder_to_boolean_mode::kAlreadyBoolean, &raw mut far1), Token::kEq, reg, kFeedbackIsEmbedded), bytecode_array_builder_to_boolean_mode::kAlreadyBoolean, &raw mut far2), Token::kAdd, reg, kFeedbackIsEmbedded), bytecode_array_builder_to_boolean_mode::kConvertToBoolean, &raw mut far3), Token::kAdd, reg, kFeedbackIsEmbedded), bytecode_array_builder_to_boolean_mode::kConvertToBoolean, &raw mut far4);
        for _ in 0..BytecodeArrayBuilderTest_ForwardJumps_Test_TestBody_kFarJumpDistance - 22 {
            BytecodeArrayBuilder::Debugger(builder);
        }
        BytecodeArrayBuilder::Bind(
            BytecodeArrayBuilder::Bind(
                BytecodeArrayBuilder::Bind(
                    BytecodeArrayBuilder::Bind(BytecodeArrayBuilder::Bind(builder, &raw mut far0), &raw mut far1),
                    &raw mut far2,
                ),
                &raw mut far3,
            ),
            &raw mut far4,
        );
        BytecodeArrayBuilder::Return(builder);
        let array = BytecodeArrayBuilder::ToBytecodeArray_Isolate(
            builder,
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                WithDefaultPlatformMixin<Test>,
                0,
            >(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
            ),
        );
        rt::local!(iterator, BytecodeArrayIterator);
        BytecodeArrayIterator::ctor(iterator, array, 0);
        let _iterator = rt::guard(iterator);
        // Ignore JumpIfNull operation.
        BytecodeArrayIterator::Advance(iterator);
        let _cmp = base_CmpEQImpl_T_T_424_3247d(BytecodeArrayIterator::current_bytecode(iterator), bytecode::kJump);
        rt::check!(_cmp, V8_Fatal, c"iterator.current_bytecode() == Bytecode::kJump");
        let _cmp = base_CmpEQImpl_T_i32_455_c5fa3(BytecodeArrayIterator::GetUnsignedImmediateOperand(iterator, 0), 22);
        rt::check!(_cmp, V8_Fatal, c"iterator.GetUnsignedImmediateOperand(0) == 22");
        BytecodeArrayIterator::Advance(iterator);
        // Ignore compare operation.
        BytecodeArrayIterator::Advance(iterator);
        let _cmp =
            base_CmpEQImpl_T_T_424_3247d(BytecodeArrayIterator::current_bytecode(iterator), bytecode::kJumpIfTrue);
        rt::check!(_cmp, V8_Fatal, c"iterator.current_bytecode() == Bytecode::kJumpIfTrue");
        let _cmp = base_CmpEQImpl_T_i32_455_c5fa3(BytecodeArrayIterator::GetUnsignedImmediateOperand(iterator, 0), 17);
        rt::check!(_cmp, V8_Fatal, c"iterator.GetUnsignedImmediateOperand(0) == 17");
        BytecodeArrayIterator::Advance(iterator);
        // Ignore compare operation.
        BytecodeArrayIterator::Advance(iterator);
        let _cmp =
            base_CmpEQImpl_T_T_424_3247d(BytecodeArrayIterator::current_bytecode(iterator), bytecode::kJumpIfFalse);
        rt::check!(_cmp, V8_Fatal, c"iterator.current_bytecode() == Bytecode::kJumpIfFalse");
        let _cmp = base_CmpEQImpl_T_i32_455_c5fa3(BytecodeArrayIterator::GetUnsignedImmediateOperand(iterator, 0), 12);
        rt::check!(_cmp, V8_Fatal, c"iterator.GetUnsignedImmediateOperand(0) == 12");
        BytecodeArrayIterator::Advance(iterator);
        // Ignore add operation.
        BytecodeArrayIterator::Advance(iterator);
        let _cmp = base_CmpEQImpl_T_T_424_3247d(
            BytecodeArrayIterator::current_bytecode(iterator),
            bytecode::kJumpIfToBooleanTrue,
        );
        rt::check!(_cmp, V8_Fatal, c"iterator.current_bytecode() == Bytecode::kJumpIfToBooleanTrue");
        let _cmp = base_CmpEQImpl_T_i32_455_c5fa3(BytecodeArrayIterator::GetUnsignedImmediateOperand(iterator, 0), 7);
        rt::check!(_cmp, V8_Fatal, c"iterator.GetUnsignedImmediateOperand(0) == 7");
        BytecodeArrayIterator::Advance(iterator);
        // Ignore add operation.
        BytecodeArrayIterator::Advance(iterator);
        let _cmp = base_CmpEQImpl_T_T_424_3247d(
            BytecodeArrayIterator::current_bytecode(iterator),
            bytecode::kJumpIfToBooleanFalse,
        );
        rt::check!(_cmp, V8_Fatal, c"iterator.current_bytecode() == Bytecode::kJumpIfToBooleanFalse");
        let _cmp = base_CmpEQImpl_T_i32_455_c5fa3(BytecodeArrayIterator::GetUnsignedImmediateOperand(iterator, 0), 2);
        rt::check!(_cmp, V8_Fatal, c"iterator.GetUnsignedImmediateOperand(0) == 2");
        BytecodeArrayIterator::Advance(iterator);
        // Ignore JumpIfNull operation.
        BytecodeArrayIterator::Advance(iterator);
        let _cmp =
            base_CmpEQImpl_T_T_424_3247d(BytecodeArrayIterator::current_bytecode(iterator), bytecode::kJumpConstant);
        rt::check!(_cmp, V8_Fatal, c"iterator.current_bytecode() == Bytecode::kJumpConstant");
        let _cmp = CmpEQImpl_Tagged_Object_ref_Tagged_Smi_ref(
            BytecodeArrayIterator::GetConstantForOperand(
                iterator,
                0,
                WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(
                    this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            )
            .internal_op_deref_const_2e33d(),
            Smi::FromInt(BytecodeArrayBuilderTest_ForwardJumps_Test_TestBody_kFarJumpDistance),
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"*(iterator.GetConstantForOperand(0, isolate())) == Smi::FromInt(kFarJumpDistance)"
        );
        BytecodeArrayIterator::Advance(iterator);
        // Ignore compare operation.
        BytecodeArrayIterator::Advance(iterator);
        let _cmp = base_CmpEQImpl_T_T_424_3247d(
            BytecodeArrayIterator::current_bytecode(iterator),
            bytecode::kJumpIfTrueConstant,
        );
        rt::check!(_cmp, V8_Fatal, c"iterator.current_bytecode() == Bytecode::kJumpIfTrueConstant");
        let _cmp = CmpEQImpl_Tagged_Object_ref_Tagged_Smi_ref(
            BytecodeArrayIterator::GetConstantForOperand(
                iterator,
                0,
                WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(
                    this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            )
            .internal_op_deref_const_2e33d(),
            Smi::FromInt(BytecodeArrayBuilderTest_ForwardJumps_Test_TestBody_kFarJumpDistance - 5),
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"*(iterator.GetConstantForOperand(0, isolate())) == Smi::FromInt(kFarJumpDistance - 5)"
        );
        BytecodeArrayIterator::Advance(iterator);
        // Ignore compare operation.
        BytecodeArrayIterator::Advance(iterator);
        let _cmp = base_CmpEQImpl_T_T_424_3247d(
            BytecodeArrayIterator::current_bytecode(iterator),
            bytecode::kJumpIfFalseConstant,
        );
        rt::check!(_cmp, V8_Fatal, c"iterator.current_bytecode() == Bytecode::kJumpIfFalseConstant");
        let _cmp = CmpEQImpl_Tagged_Object_ref_Tagged_Smi_ref(
            BytecodeArrayIterator::GetConstantForOperand(
                iterator,
                0,
                WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(
                    this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            )
            .internal_op_deref_const_2e33d(),
            Smi::FromInt(BytecodeArrayBuilderTest_ForwardJumps_Test_TestBody_kFarJumpDistance - 10),
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"*(iterator.GetConstantForOperand(0, isolate())) == Smi::FromInt(kFarJumpDistance - 10)"
        );
        BytecodeArrayIterator::Advance(iterator);
        // Ignore add operation.
        BytecodeArrayIterator::Advance(iterator);
        let _cmp = base_CmpEQImpl_T_T_424_3247d(
            BytecodeArrayIterator::current_bytecode(iterator),
            bytecode::kJumpIfToBooleanTrueConstant,
        );
        rt::check!(_cmp, V8_Fatal, c"iterator.current_bytecode() == Bytecode::kJumpIfToBooleanTrueConstant");
        let _cmp = CmpEQImpl_Tagged_Object_ref_Tagged_Smi_ref(
            BytecodeArrayIterator::GetConstantForOperand(
                iterator,
                0,
                WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(
                    this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            )
            .internal_op_deref_const_2e33d(),
            Smi::FromInt(BytecodeArrayBuilderTest_ForwardJumps_Test_TestBody_kFarJumpDistance - 15),
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"*(iterator.GetConstantForOperand(0, isolate())) == Smi::FromInt(kFarJumpDistance - 15)"
        );
        BytecodeArrayIterator::Advance(iterator);
        // Ignore add operation.
        BytecodeArrayIterator::Advance(iterator);
        let _cmp = base_CmpEQImpl_T_T_424_3247d(
            BytecodeArrayIterator::current_bytecode(iterator),
            bytecode::kJumpIfToBooleanFalseConstant,
        );
        rt::check!(_cmp, V8_Fatal, c"iterator.current_bytecode() == Bytecode::kJumpIfToBooleanFalseConstant");
        let _cmp = CmpEQImpl_Tagged_Object_ref_Tagged_Smi_ref(
            BytecodeArrayIterator::GetConstantForOperand(
                iterator,
                0,
                WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(
                    this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            )
            .internal_op_deref_const_2e33d(),
            Smi::FromInt(BytecodeArrayBuilderTest_ForwardJumps_Test_TestBody_kFarJumpDistance - 20),
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"*(iterator.GetConstantForOperand(0, isolate())) == Smi::FromInt(kFarJumpDistance - 20)"
        );
        BytecodeArrayIterator::Advance(iterator);
    }
}

pub static BytecodeArrayBuilderTest_ForwardJumps_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BytecodeArrayBuilderTest_ForwardJumps_Test_test_info_() {
    *BytecodeArrayBuilderTest_ForwardJumps_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2bf4);
        string::ctor_0(t_1.p(), c"BytecodeArrayBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ForwardJumps".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    708,
                );
                t_2.live()
            },
            GetTypeId_BytecodeArrayBuilderTest(),
            SuiteApiResolver::<BytecodeArrayBuilderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                708,
            ),
            SuiteApiResolver::<BytecodeArrayBuilderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                708,
            ),
            unique_ptr_2bf4::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BytecodeArrayBuilderTest_ForwardJumps_Test>>(
                    TestFactoryImpl::<BytecodeArrayBuilderTest_ForwardJumps_Test>::internal_new_1dfdd(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeArrayBuilderTest_ForwardJumps_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BytecodeArrayBuilderTest::dtor(this as *mut BytecodeArrayBuilderTest); }
}

pub const BytecodeArrayBuilderTest_ForwardJumps_Test_TestBody_kFarJumpDistance: i32 = 256 + 20;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayBuilderTest_BackwardJumps_Test {
    pub base: BytecodeArrayBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayBuilderTest_BackwardJumps_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeArrayBuilderTest_BackwardJumps_Test),
    pub delete: unsafe fn(*mut BytecodeArrayBuilderTest_BackwardJumps_Test),
    pub SetUp: unsafe fn(*mut BytecodeArrayBuilderTest_BackwardJumps_Test),
    pub TearDown: unsafe fn(*mut BytecodeArrayBuilderTest_BackwardJumps_Test),
    pub TestBody: unsafe fn(*mut BytecodeArrayBuilderTest_BackwardJumps_Test),
    pub Setup: unsafe fn(*mut BytecodeArrayBuilderTest_BackwardJumps_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeArrayBuilderTest_BackwardJumps_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeArrayBuilderTest_BackwardJumps_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeArrayBuilderTest_BackwardJumps_Test_vtable {
        destroy: BytecodeArrayBuilderTest_BackwardJumps_Test::dtor,
        delete: |p0| unsafe {
            BytecodeArrayBuilderTest_BackwardJumps_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BytecodeArrayBuilderTest_BackwardJumps_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BytecodeArrayBuilderTest_BackwardJumps_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BytecodeArrayBuilderTest::ctor(this as *mut BytecodeArrayBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const BytecodeArrayBuilderTest_BackwardJumps_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(builder, BytecodeArrayBuilder);
        BytecodeArrayBuilder::ctor(
            builder,
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            1,
            1,
            std::ptr::null_mut::<FeedbackVectorSpec>(),
            SourcePositionTableBuilder::RECORD_SOURCE_POSITIONS,
        );
        let _builder = rt::guard(builder);
        let mut end = BytecodeLabel::new();
        BytecodeArrayBuilder::JumpIfNull(builder, &raw mut end);
        let mut after_loop = BytecodeLabel::new();
        // Conditional jump to force the code after the JumpLoop to be live.
        // Technically this jump is illegal because it's jumping into the middle of
        // the subsequent loops, but that's ok for this unit test.
        let mut loop_header = BytecodeLoopHeader::new();
        BytecodeArrayBuilder::Bind(
            BytecodeArrayBuilder::JumpLoop(
                BytecodeArrayBuilder::Bind_BytecodeLoopHeader_ptr(
                    BytecodeArrayBuilder::JumpIfNull(builder, &raw mut after_loop),
                    &raw mut loop_header,
                ),
                &raw mut loop_header,
                0,
                0,
                0,
            ),
            &raw mut after_loop,
        );
        for _ in 0..42i32 {
            let mut also_after_loop = BytecodeLabel::new();
            // Conditional jump to force the code after the JumpLoop to be live.
            BytecodeArrayBuilder::Bind(
                BytecodeArrayBuilder::JumpLoop(
                    BytecodeArrayBuilder::JumpIfNull(builder, &raw mut also_after_loop),
                    &raw mut loop_header,
                    0,
                    0,
                    0,
                ),
                &raw mut also_after_loop,
            );
        }
        // Add padding to force wide backwards jumps.
        for _ in 0..256i32 {
            BytecodeArrayBuilder::Debugger(builder);
        }
        BytecodeArrayBuilder::JumpLoop(builder, &raw mut loop_header, 0, 0, 0);
        BytecodeArrayBuilder::Bind(builder, &raw mut end);
        BytecodeArrayBuilder::Return(builder);
        let array = BytecodeArrayBuilder::ToBytecodeArray_Isolate(
            builder,
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                WithDefaultPlatformMixin<Test>,
                0,
            >(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
            ),
        );
        rt::local!(iterator, BytecodeArrayIterator);
        BytecodeArrayIterator::ctor(iterator, array, 0);
        let _iterator = rt::guard(iterator);
        // Ignore the JumpIfNull to the end
        BytecodeArrayIterator::Advance(iterator);
        // Ignore the JumpIfNull to after the first JumpLoop
        BytecodeArrayIterator::Advance(iterator);
        let _cmp = base_CmpEQImpl_T_T_424_3247d(BytecodeArrayIterator::current_bytecode(iterator), bytecode::kJumpLoop);
        rt::check!(_cmp, V8_Fatal, c"iterator.current_bytecode() == Bytecode::kJumpLoop");
        let _cmp = base_CmpEQImpl_T_i32_455_c5fa3(BytecodeArrayIterator::GetUnsignedImmediateOperand(iterator, 0), 0);
        rt::check!(_cmp, V8_Fatal, c"iterator.GetUnsignedImmediateOperand(0) == 0");
        BytecodeArrayIterator::Advance(iterator);
        for i in 0..42u32 {
            // Ignore the JumpIfNull to after the JumpLoop
            BytecodeArrayIterator::Advance(iterator);
            let _cmp =
                base_CmpEQImpl_T_T_424_3247d(BytecodeArrayIterator::current_bytecode(iterator), bytecode::kJumpLoop);
            rt::check!(_cmp, V8_Fatal, c"iterator.current_bytecode() == Bytecode::kJumpLoop");
            let _cmp = base_CmpEQImpl_T_T_424_2e9a3(
                BytecodeArrayIterator::current_operand_scale(iterator),
                operand_scale::kSingle,
            );
            rt::check!(_cmp, V8_Fatal, c"iterator.current_operand_scale() == OperandScale::kSingle");
            let _cmp = base_CmpEQImpl_T_T_424_52daf(Bytecodes::NumberOfOperands(bytecode::kJumpLoop), 3);
            rt::check!(_cmp, V8_Fatal, c"Bytecodes::NumberOfOperands(Bytecode::kJumpLoop) == 3");
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                BytecodeArrayIterator::GetUnsignedImmediateOperand(iterator, 0),
                i.wrapping_mul(6).wrapping_add(6),
            );
            rt::check!(_cmp, V8_Fatal, c"iterator.GetUnsignedImmediateOperand(0) == i * 6 + 6");
            BytecodeArrayIterator::Advance(iterator);
        }
        // Check padding to force wide backwards jumps.
        for _ in 0..256i32 {
            let _cmp =
                base_CmpEQImpl_T_T_424_3247d(BytecodeArrayIterator::current_bytecode(iterator), bytecode::kDebugger);
            rt::check!(_cmp, V8_Fatal, c"iterator.current_bytecode() == Bytecode::kDebugger");
            BytecodeArrayIterator::Advance(iterator);
        }
        let _cmp = base_CmpEQImpl_T_T_424_3247d(BytecodeArrayIterator::current_bytecode(iterator), bytecode::kJumpLoop);
        rt::check!(_cmp, V8_Fatal, c"iterator.current_bytecode() == Bytecode::kJumpLoop");
        let _cmp = base_CmpEQImpl_T_T_424_2e9a3(
            BytecodeArrayIterator::current_operand_scale(iterator),
            operand_scale::kDouble,
        );
        rt::check!(_cmp, V8_Fatal, c"iterator.current_operand_scale() == OperandScale::kDouble");
        let _cmp = base_CmpEQImpl_T_i32_455_c5fa3(
            BytecodeArrayIterator::GetUnsignedImmediateOperand(iterator, 0),
            42 * 6 + 1 + 256 + 4,
        );
        rt::check!(_cmp, V8_Fatal, c"iterator.GetUnsignedImmediateOperand(0) == 42 * 6 + 1 + 256 + 4");
        BytecodeArrayIterator::Advance(iterator);
        let _cmp = base_CmpEQImpl_T_T_424_3247d(BytecodeArrayIterator::current_bytecode(iterator), bytecode::kReturn);
        rt::check!(_cmp, V8_Fatal, c"iterator.current_bytecode() == Bytecode::kReturn");
        BytecodeArrayIterator::Advance(iterator);
        rt::check!(BytecodeArrayIterator::done(iterator), V8_Fatal, c"iterator.done()");
    }
}

pub static BytecodeArrayBuilderTest_BackwardJumps_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BytecodeArrayBuilderTest_BackwardJumps_Test_test_info_() {
    *BytecodeArrayBuilderTest_BackwardJumps_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fcdb);
        string::ctor_0(t_1.p(), c"BytecodeArrayBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BackwardJumps".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    833,
                );
                t_2.live()
            },
            GetTypeId_BytecodeArrayBuilderTest(),
            SuiteApiResolver::<BytecodeArrayBuilderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                833,
            ),
            SuiteApiResolver::<BytecodeArrayBuilderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                833,
            ),
            unique_ptr_fcdb::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BytecodeArrayBuilderTest_BackwardJumps_Test>>(
                    TestFactoryImpl::<BytecodeArrayBuilderTest_BackwardJumps_Test>::internal_new_ad09a(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeArrayBuilderTest_BackwardJumps_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BytecodeArrayBuilderTest::dtor(this as *mut BytecodeArrayBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayBuilderTest_SmallSwitch_Test {
    pub base: BytecodeArrayBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayBuilderTest_SmallSwitch_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeArrayBuilderTest_SmallSwitch_Test),
    pub delete: unsafe fn(*mut BytecodeArrayBuilderTest_SmallSwitch_Test),
    pub SetUp: unsafe fn(*mut BytecodeArrayBuilderTest_SmallSwitch_Test),
    pub TearDown: unsafe fn(*mut BytecodeArrayBuilderTest_SmallSwitch_Test),
    pub TestBody: unsafe fn(*mut BytecodeArrayBuilderTest_SmallSwitch_Test),
    pub Setup: unsafe fn(*mut BytecodeArrayBuilderTest_SmallSwitch_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeArrayBuilderTest_SmallSwitch_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeArrayBuilderTest_SmallSwitch_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeArrayBuilderTest_SmallSwitch_Test_vtable {
        destroy: BytecodeArrayBuilderTest_SmallSwitch_Test::dtor,
        delete: |p0| unsafe {
            BytecodeArrayBuilderTest_SmallSwitch_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BytecodeArrayBuilderTest_SmallSwitch_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BytecodeArrayBuilderTest_SmallSwitch_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BytecodeArrayBuilderTest::ctor(this as *mut BytecodeArrayBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const BytecodeArrayBuilderTest_SmallSwitch_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(builder, BytecodeArrayBuilder);
        BytecodeArrayBuilder::ctor(
            builder,
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            1,
            1,
            std::ptr::null_mut::<FeedbackVectorSpec>(),
            SourcePositionTableBuilder::RECORD_SOURCE_POSITIONS,
        );
        let _builder = rt::guard(builder);
        // Small jump table that fits into the single-size constant pool
        let small_jump_table_size: i32 = 5;
        let small_jump_table_base: i32 = -2;
        let small_jump_table =
            BytecodeArrayBuilder::AllocateJumpTable(builder, small_jump_table_size, small_jump_table_base);
        BytecodeArrayBuilder::SwitchOnSmiNoFeedback(
            BytecodeArrayBuilder::LoadLiteral_Tagged_Smi(builder, Smi::FromInt(7)),
            small_jump_table,
        );
        for i in 0..small_jump_table_size {
            BytecodeArrayBuilder::Debugger(BytecodeArrayBuilder::Bind_BytecodeJumpTable_ptr(
                builder,
                small_jump_table,
                small_jump_table_base.wrapping_add(i),
            ));
        }
        BytecodeArrayBuilder::Return(builder);
        let array = BytecodeArrayBuilder::ToBytecodeArray_Isolate(
            builder,
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                WithDefaultPlatformMixin<Test>,
                0,
            >(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
            ),
        );
        rt::local!(iterator, BytecodeArrayIterator);
        BytecodeArrayIterator::ctor(iterator, array, 0);
        let _iterator = rt::guard(iterator);
        let _cmp = base_CmpEQImpl_T_T_424_3247d(BytecodeArrayIterator::current_bytecode(iterator), bytecode::kLdaSmi);
        rt::check!(_cmp, V8_Fatal, c"iterator.current_bytecode() == Bytecode::kLdaSmi");
        BytecodeArrayIterator::Advance(iterator);
        let _cmp = base_CmpEQImpl_T_T_424_3247d(
            BytecodeArrayIterator::current_bytecode(iterator),
            bytecode::kSwitchOnSmiNoFeedback,
        );
        rt::check!(_cmp, V8_Fatal, c"iterator.current_bytecode() == Bytecode::kSwitchOnSmiNoFeedback");
        let _cmp = base_CmpEQImpl_T_T_424_2e9a3(
            BytecodeArrayIterator::current_operand_scale(iterator),
            operand_scale::kSingle,
        );
        rt::check!(_cmp, V8_Fatal, c"iterator.current_operand_scale() == OperandScale::kSingle");
        let mut i: i32 = 0;
        let switch_end = BytecodeArrayIterator::current_offset(iterator)
            .wrapping_add(BytecodeArrayIterator::current_bytecode_size(iterator));
        let range_1 = BytecodeArrayIterator::GetJumpTableTargetOffsets(iterator);
        let mut begin_1 = JumpTableTargetOffsets::begin(&raw const range_1);
        let end_1 = JumpTableTargetOffsets::end(&raw const range_1);
        while JumpTableTargetOffsets_iterator::op_ne(&raw mut begin_1, &raw const end_1) {
            let entry = JumpTableTargetOffsets_iterator::op_deref(&raw mut begin_1);
            let _cmp = base_CmpEQImpl_T_T_424_52daf(entry.case_value, small_jump_table_base.wrapping_add(i));
            rt::check!(_cmp, V8_Fatal, c"entry.case_value == small_jump_table_base + i");
            let _cmp = base_CmpEQImpl_T_T_424_52daf(entry.target_offset, switch_end.wrapping_add(i));
            rt::check!(_cmp, V8_Fatal, c"entry.target_offset == switch_end + i");
            i = i.wrapping_add(1);
            JumpTableTargetOffsets_iterator::op_inc(&raw mut begin_1);
        }
        let _cmp = base_CmpEQImpl_T_T_424_52daf(i, small_jump_table_size);
        rt::check!(_cmp, V8_Fatal, c"i == small_jump_table_size");
        BytecodeArrayIterator::Advance(iterator);
        for _ in 0..small_jump_table_size {
            let _cmp =
                base_CmpEQImpl_T_T_424_3247d(BytecodeArrayIterator::current_bytecode(iterator), bytecode::kDebugger);
            rt::check!(_cmp, V8_Fatal, c"iterator.current_bytecode() == Bytecode::kDebugger");
            BytecodeArrayIterator::Advance(iterator);
        }
        let _cmp = base_CmpEQImpl_T_T_424_3247d(BytecodeArrayIterator::current_bytecode(iterator), bytecode::kReturn);
        rt::check!(_cmp, V8_Fatal, c"iterator.current_bytecode() == Bytecode::kReturn");
        BytecodeArrayIterator::Advance(iterator);
        rt::check!(BytecodeArrayIterator::done(iterator), V8_Fatal, c"iterator.done()");
    }
}

pub static BytecodeArrayBuilderTest_SmallSwitch_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BytecodeArrayBuilderTest_SmallSwitch_Test_test_info_() {
    *BytecodeArrayBuilderTest_SmallSwitch_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_ea0f);
            string::ctor_0(t_1.p(), c"BytecodeArrayBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"SmallSwitch".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        900,
                    );
                    t_2.live()
                },
                GetTypeId_BytecodeArrayBuilderTest(),
                SuiteApiResolver::<BytecodeArrayBuilderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                    900,
                ),
                SuiteApiResolver::<BytecodeArrayBuilderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                    900,
                ),
                unique_ptr_ea0f::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<BytecodeArrayBuilderTest_SmallSwitch_Test>>(
                        TestFactoryImpl::<BytecodeArrayBuilderTest_SmallSwitch_Test>::internal_new_c5a2e(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl BytecodeArrayBuilderTest_SmallSwitch_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BytecodeArrayBuilderTest::dtor(this as *mut BytecodeArrayBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayBuilderTest_WideSwitch_Test {
    pub base: BytecodeArrayBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayBuilderTest_WideSwitch_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeArrayBuilderTest_WideSwitch_Test),
    pub delete: unsafe fn(*mut BytecodeArrayBuilderTest_WideSwitch_Test),
    pub SetUp: unsafe fn(*mut BytecodeArrayBuilderTest_WideSwitch_Test),
    pub TearDown: unsafe fn(*mut BytecodeArrayBuilderTest_WideSwitch_Test),
    pub TestBody: unsafe fn(*mut BytecodeArrayBuilderTest_WideSwitch_Test),
    pub Setup: unsafe fn(*mut BytecodeArrayBuilderTest_WideSwitch_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeArrayBuilderTest_WideSwitch_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeArrayBuilderTest_WideSwitch_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeArrayBuilderTest_WideSwitch_Test_vtable {
        destroy: BytecodeArrayBuilderTest_WideSwitch_Test::dtor,
        delete: |p0| unsafe {
            BytecodeArrayBuilderTest_WideSwitch_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BytecodeArrayBuilderTest_WideSwitch_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BytecodeArrayBuilderTest_WideSwitch_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BytecodeArrayBuilderTest::ctor(this as *mut BytecodeArrayBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const BytecodeArrayBuilderTest_WideSwitch_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(builder, BytecodeArrayBuilder);
        BytecodeArrayBuilder::ctor(
            builder,
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            1,
            1,
            std::ptr::null_mut::<FeedbackVectorSpec>(),
            SourcePositionTableBuilder::RECORD_SOURCE_POSITIONS,
        );
        let _builder = rt::guard(builder);
        // Large jump table that requires a wide Switch bytecode.
        let large_jump_table_size: i32 = 256;
        let large_jump_table_base: i32 = -10;
        let large_jump_table =
            BytecodeArrayBuilder::AllocateJumpTable(builder, large_jump_table_size, large_jump_table_base);
        BytecodeArrayBuilder::SwitchOnSmiNoFeedback(
            BytecodeArrayBuilder::LoadLiteral_Tagged_Smi(builder, Smi::FromInt(7)),
            large_jump_table,
        );
        for i in 0..large_jump_table_size {
            BytecodeArrayBuilder::Debugger(BytecodeArrayBuilder::Bind_BytecodeJumpTable_ptr(
                builder,
                large_jump_table,
                large_jump_table_base.wrapping_add(i),
            ));
        }
        BytecodeArrayBuilder::Return(builder);
        let array = BytecodeArrayBuilder::ToBytecodeArray_Isolate(
            builder,
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                WithDefaultPlatformMixin<Test>,
                0,
            >(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
            ),
        );
        rt::local!(iterator, BytecodeArrayIterator);
        BytecodeArrayIterator::ctor(iterator, array, 0);
        let _iterator = rt::guard(iterator);
        let _cmp = base_CmpEQImpl_T_T_424_3247d(BytecodeArrayIterator::current_bytecode(iterator), bytecode::kLdaSmi);
        rt::check!(_cmp, V8_Fatal, c"iterator.current_bytecode() == Bytecode::kLdaSmi");
        BytecodeArrayIterator::Advance(iterator);
        let _cmp = base_CmpEQImpl_T_T_424_3247d(
            BytecodeArrayIterator::current_bytecode(iterator),
            bytecode::kSwitchOnSmiNoFeedback,
        );
        rt::check!(_cmp, V8_Fatal, c"iterator.current_bytecode() == Bytecode::kSwitchOnSmiNoFeedback");
        let _cmp = base_CmpEQImpl_T_T_424_2e9a3(
            BytecodeArrayIterator::current_operand_scale(iterator),
            operand_scale::kDouble,
        );
        rt::check!(_cmp, V8_Fatal, c"iterator.current_operand_scale() == OperandScale::kDouble");
        let mut i: i32 = 0;
        let switch_end = BytecodeArrayIterator::current_offset(iterator)
            .wrapping_add(BytecodeArrayIterator::current_bytecode_size(iterator));
        let range_1 = BytecodeArrayIterator::GetJumpTableTargetOffsets(iterator);
        let mut begin_1 = JumpTableTargetOffsets::begin(&raw const range_1);
        let end_1 = JumpTableTargetOffsets::end(&raw const range_1);
        while JumpTableTargetOffsets_iterator::op_ne(&raw mut begin_1, &raw const end_1) {
            let entry = JumpTableTargetOffsets_iterator::op_deref(&raw mut begin_1);
            let _cmp = base_CmpEQImpl_T_T_424_52daf(entry.case_value, large_jump_table_base.wrapping_add(i));
            rt::check!(_cmp, V8_Fatal, c"entry.case_value == large_jump_table_base + i");
            let _cmp = base_CmpEQImpl_T_T_424_52daf(entry.target_offset, switch_end.wrapping_add(i));
            rt::check!(_cmp, V8_Fatal, c"entry.target_offset == switch_end + i");
            i = i.wrapping_add(1);
            JumpTableTargetOffsets_iterator::op_inc(&raw mut begin_1);
        }
        let _cmp = base_CmpEQImpl_T_T_424_52daf(i, large_jump_table_size);
        rt::check!(_cmp, V8_Fatal, c"i == large_jump_table_size");
        BytecodeArrayIterator::Advance(iterator);
        for _ in 0..large_jump_table_size {
            let _cmp =
                base_CmpEQImpl_T_T_424_3247d(BytecodeArrayIterator::current_bytecode(iterator), bytecode::kDebugger);
            rt::check!(_cmp, V8_Fatal, c"iterator.current_bytecode() == Bytecode::kDebugger");
            BytecodeArrayIterator::Advance(iterator);
        }
        let _cmp = base_CmpEQImpl_T_T_424_3247d(BytecodeArrayIterator::current_bytecode(iterator), bytecode::kReturn);
        rt::check!(_cmp, V8_Fatal, c"iterator.current_bytecode() == Bytecode::kReturn");
        BytecodeArrayIterator::Advance(iterator);
        rt::check!(BytecodeArrayIterator::done(iterator), V8_Fatal, c"iterator.done()");
    }
}

pub static BytecodeArrayBuilderTest_WideSwitch_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BytecodeArrayBuilderTest_WideSwitch_Test_test_info_() {
    *BytecodeArrayBuilderTest_WideSwitch_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_6ded);
            string::ctor_0(t_1.p(), c"BytecodeArrayBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"WideSwitch".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        948,
                    );
                    t_2.live()
                },
                GetTypeId_BytecodeArrayBuilderTest(),
                SuiteApiResolver::<BytecodeArrayBuilderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                    948,
                ),
                SuiteApiResolver::<BytecodeArrayBuilderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                    948,
                ),
                unique_ptr_6ded::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<BytecodeArrayBuilderTest_WideSwitch_Test>>(
                        TestFactoryImpl::<BytecodeArrayBuilderTest_WideSwitch_Test>::internal_new_75154(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl BytecodeArrayBuilderTest_WideSwitch_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BytecodeArrayBuilderTest::dtor(this as *mut BytecodeArrayBuilderTest); }
}
