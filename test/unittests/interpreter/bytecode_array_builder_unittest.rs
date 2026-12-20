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
        // Prevent peephole optimization
        // LdaSmi, Star -> LdrSmi.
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
        rt::local!(end, [BytecodeLabel; 12]);
        rt::construct_array(end as *mut BytecodeLabel, rt::len(end), |e_9| *e_9 = BytecodeLabel::new());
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
                                                                &raw mut (*end)[0],
                                                            ),
                                                            &raw mut after_jump,
                                                        ),
                                                        bytecode_array_builder_to_boolean_mode::kConvertToBoolean,
                                                        &raw mut (*end)[1],
                                                    ),
                                                    bytecode_array_builder_to_boolean_mode::kAlreadyBoolean,
                                                    &raw mut (*end)[2],
                                                ),
                                                bytecode_array_builder_to_boolean_mode::kConvertToBoolean,
                                                &raw mut (*end)[3],
                                            ),
                                            bytecode_array_builder_to_boolean_mode::kAlreadyBoolean,
                                            &raw mut (*end)[4],
                                        ),
                                        &raw mut (*end)[5],
                                    ),
                                    &raw mut (*end)[6],
                                ),
                                &raw mut (*end)[7],
                            ),
                            &raw mut (*end)[8],
                        ),
                        &raw mut (*end)[9],
                    ),
                    AstValueFactory::prototype_string(ast_factory),
                ),
                &raw mut (*end)[10],
            ),
            &raw mut (*end)[11],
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
        while i < rt::len(end) {
            BytecodeArrayBuilder::Bind(builder, (end as *mut BytecodeLabel).add(i));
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
            let p_10 = vector_i32::op_index(scorecard, code as usize);
            *p_10 = (*p_10).wrapping_add(1);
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
                let p_11 = vector_i32::op_index(scorecard, code as usize);
                *p_11 = (*p_11).wrapping_add(1);
                final_bytecode = Bytecodes::FromByte(code);
            }
            i = i.wrapping_add(prefix_offset.wrapping_add(Bytecodes::Size(final_bytecode, operand_scale)));
        }
        // Insert entry for illegal bytecode as this is never willingly emitted.
        *vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kIllegal) as usize) = 1;
        // This bytecode is too inconvenient to test manually.
        *vector_i32::op_index(scorecard, Bytecodes::ToByte(bytecode::kFindNonDefaultConstructorOrConstruct) as usize) =
            1;
        // Check return occurs at the end and only once in the BytecodeArray.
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
                        rt::temp!(t_12, Message);
                        rt::temp!(t_14, AssertHelper);
                        Message::ctor(t_12.p());
                        let a_13 = t_12.live() as *const Message;
                        AssertHelper::ctor(
                            t_14.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_14.live(), a_13);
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
                        rt::temp!(t_15, Message);
                        rt::temp!(t_17, AssertHelper);
                        Message::ctor(t_15.p());
                        let a_16 = t_15.live() as *const Message;
                        AssertHelper::ctor(
                            t_17.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_17.live(), a_16);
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
                        rt::temp!(t_18, Message);
                        rt::temp!(t_20, AssertHelper);
                        Message::ctor(t_18.p());
                        let a_19 = t_18.live() as *const Message;
                        AssertHelper::ctor(
                            t_20.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_20.live(), a_19);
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
                        rt::temp!(t_21, Message);
                        rt::temp!(t_23, AssertHelper);
                        Message::ctor(t_21.p());
                        let a_22 = t_21.live() as *const Message;
                        AssertHelper::ctor(
                            t_23.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_23.live(), a_22);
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
                        rt::temp!(t_24, Message);
                        rt::temp!(t_26, AssertHelper);
                        Message::ctor(t_24.p());
                        let a_25 = t_24.live() as *const Message;
                        AssertHelper::ctor(
                            t_26.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_26.live(), a_25);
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
                        rt::temp!(t_27, Message);
                        rt::temp!(t_29, AssertHelper);
                        Message::ctor(t_27.p());
                        let a_28 = t_27.live() as *const Message;
                        AssertHelper::ctor(
                            t_29.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_29.live(), a_28);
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
                        rt::temp!(t_30, Message);
                        rt::temp!(t_32, AssertHelper);
                        Message::ctor(t_30.p());
                        let a_31 = t_30.live() as *const Message;
                        AssertHelper::ctor(
                            t_32.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_32.live(), a_31);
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
                        rt::temp!(t_33, Message);
                        rt::temp!(t_35, AssertHelper);
                        Message::ctor(t_33.p());
                        let a_34 = t_33.live() as *const Message;
                        AssertHelper::ctor(
                            t_35.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_35.live(), a_34);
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
                        rt::temp!(t_36, Message);
                        rt::temp!(t_38, AssertHelper);
                        Message::ctor(t_36.p());
                        let a_37 = t_36.live() as *const Message;
                        AssertHelper::ctor(
                            t_38.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_38.live(), a_37);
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
                        rt::temp!(t_39, Message);
                        rt::temp!(t_41, AssertHelper);
                        Message::ctor(t_39.p());
                        let a_40 = t_39.live() as *const Message;
                        AssertHelper::ctor(
                            t_41.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_41.live(), a_40);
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
                        rt::temp!(t_42, Message);
                        rt::temp!(t_44, AssertHelper);
                        Message::ctor(t_42.p());
                        let a_43 = t_42.live() as *const Message;
                        AssertHelper::ctor(
                            t_44.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_44.live(), a_43);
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
                        rt::temp!(t_45, Message);
                        rt::temp!(t_47, AssertHelper);
                        Message::ctor(t_45.p());
                        let a_46 = t_45.live() as *const Message;
                        AssertHelper::ctor(
                            t_47.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_47.live(), a_46);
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
                        rt::temp!(t_48, Message);
                        rt::temp!(t_50, AssertHelper);
                        Message::ctor(t_48.p());
                        let a_49 = t_48.live() as *const Message;
                        AssertHelper::ctor(
                            t_50.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_50.live(), a_49);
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
                        rt::temp!(t_51, Message);
                        rt::temp!(t_53, AssertHelper);
                        Message::ctor(t_51.p());
                        let a_52 = t_51.live() as *const Message;
                        AssertHelper::ctor(
                            t_53.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_53.live(), a_52);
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
                        rt::temp!(t_54, Message);
                        rt::temp!(t_56, AssertHelper);
                        Message::ctor(t_54.p());
                        let a_55 = t_54.live() as *const Message;
                        AssertHelper::ctor(
                            t_56.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_56.live(), a_55);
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
                        rt::temp!(t_57, Message);
                        rt::temp!(t_59, AssertHelper);
                        Message::ctor(t_57.p());
                        let a_58 = t_57.live() as *const Message;
                        AssertHelper::ctor(
                            t_59.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_59.live(), a_58);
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
                        rt::temp!(t_60, Message);
                        rt::temp!(t_62, AssertHelper);
                        Message::ctor(t_60.p());
                        let a_61 = t_60.live() as *const Message;
                        AssertHelper::ctor(
                            t_62.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_62.live(), a_61);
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
                        rt::temp!(t_63, Message);
                        rt::temp!(t_65, AssertHelper);
                        Message::ctor(t_63.p());
                        let a_64 = t_63.live() as *const Message;
                        AssertHelper::ctor(
                            t_65.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_65.live(), a_64);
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
                        rt::temp!(t_66, Message);
                        rt::temp!(t_68, AssertHelper);
                        Message::ctor(t_66.p());
                        let a_67 = t_66.live() as *const Message;
                        AssertHelper::ctor(
                            t_68.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_68.live(), a_67);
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
                        rt::temp!(t_69, Message);
                        rt::temp!(t_71, AssertHelper);
                        Message::ctor(t_69.p());
                        let a_70 = t_69.live() as *const Message;
                        AssertHelper::ctor(
                            t_71.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_71.live(), a_70);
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
                        rt::temp!(t_72, Message);
                        rt::temp!(t_74, AssertHelper);
                        Message::ctor(t_72.p());
                        let a_73 = t_72.live() as *const Message;
                        AssertHelper::ctor(
                            t_74.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_74.live(), a_73);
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
                        rt::temp!(t_75, Message);
                        rt::temp!(t_77, AssertHelper);
                        Message::ctor(t_75.p());
                        let a_76 = t_75.live() as *const Message;
                        AssertHelper::ctor(
                            t_77.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_77.live(), a_76);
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
                        rt::temp!(t_78, Message);
                        rt::temp!(t_80, AssertHelper);
                        Message::ctor(t_78.p());
                        let a_79 = t_78.live() as *const Message;
                        AssertHelper::ctor(
                            t_80.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_80.live(), a_79);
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
                        rt::temp!(t_81, Message);
                        rt::temp!(t_83, AssertHelper);
                        Message::ctor(t_81.p());
                        let a_82 = t_81.live() as *const Message;
                        AssertHelper::ctor(
                            t_83.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_83.live(), a_82);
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
                        rt::temp!(t_84, Message);
                        rt::temp!(t_86, AssertHelper);
                        Message::ctor(t_84.p());
                        let a_85 = t_84.live() as *const Message;
                        AssertHelper::ctor(
                            t_86.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_86.live(), a_85);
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
                        rt::temp!(t_87, Message);
                        rt::temp!(t_89, AssertHelper);
                        Message::ctor(t_87.p());
                        let a_88 = t_87.live() as *const Message;
                        AssertHelper::ctor(
                            t_89.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_89.live(), a_88);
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
                        rt::temp!(t_90, Message);
                        rt::temp!(t_92, AssertHelper);
                        Message::ctor(t_90.p());
                        let a_91 = t_90.live() as *const Message;
                        AssertHelper::ctor(
                            t_92.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_92.live(), a_91);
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
                        rt::temp!(t_93, Message);
                        rt::temp!(t_95, AssertHelper);
                        Message::ctor(t_93.p());
                        let a_94 = t_93.live() as *const Message;
                        AssertHelper::ctor(
                            t_95.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_95.live(), a_94);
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
                        rt::temp!(t_96, Message);
                        rt::temp!(t_98, AssertHelper);
                        Message::ctor(t_96.p());
                        let a_97 = t_96.live() as *const Message;
                        AssertHelper::ctor(
                            t_98.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_98.live(), a_97);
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
                        rt::temp!(t_99, Message);
                        rt::temp!(t_101, AssertHelper);
                        Message::ctor(t_99.p());
                        let a_100 = t_99.live() as *const Message;
                        AssertHelper::ctor(
                            t_101.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_101.live(), a_100);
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
                        rt::temp!(t_102, Message);
                        rt::temp!(t_104, AssertHelper);
                        Message::ctor(t_102.p());
                        let a_103 = t_102.live() as *const Message;
                        AssertHelper::ctor(
                            t_104.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_104.live(), a_103);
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
                        rt::temp!(t_105, Message);
                        rt::temp!(t_107, AssertHelper);
                        Message::ctor(t_105.p());
                        let a_106 = t_105.live() as *const Message;
                        AssertHelper::ctor(
                            t_107.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_107.live(), a_106);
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
                        rt::temp!(t_108, Message);
                        rt::temp!(t_110, AssertHelper);
                        Message::ctor(t_108.p());
                        let a_109 = t_108.live() as *const Message;
                        AssertHelper::ctor(
                            t_110.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_110.live(), a_109);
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
                        rt::temp!(t_111, Message);
                        rt::temp!(t_113, AssertHelper);
                        Message::ctor(t_111.p());
                        let a_112 = t_111.live() as *const Message;
                        AssertHelper::ctor(
                            t_113.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_113.live(), a_112);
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
                        rt::temp!(t_114, Message);
                        rt::temp!(t_116, AssertHelper);
                        Message::ctor(t_114.p());
                        let a_115 = t_114.live() as *const Message;
                        AssertHelper::ctor(
                            t_116.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_116.live(), a_115);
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
                        rt::temp!(t_117, Message);
                        rt::temp!(t_119, AssertHelper);
                        Message::ctor(t_117.p());
                        let a_118 = t_117.live() as *const Message;
                        AssertHelper::ctor(
                            t_119.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_119.live(), a_118);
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
                        rt::temp!(t_120, Message);
                        rt::temp!(t_122, AssertHelper);
                        Message::ctor(t_120.p());
                        let a_121 = t_120.live() as *const Message;
                        AssertHelper::ctor(
                            t_122.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_122.live(), a_121);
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
                        rt::temp!(t_123, Message);
                        rt::temp!(t_125, AssertHelper);
                        Message::ctor(t_123.p());
                        let a_124 = t_123.live() as *const Message;
                        AssertHelper::ctor(
                            t_125.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_125.live(), a_124);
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
                        rt::temp!(t_126, Message);
                        rt::temp!(t_128, AssertHelper);
                        Message::ctor(t_126.p());
                        let a_127 = t_126.live() as *const Message;
                        AssertHelper::ctor(
                            t_128.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_128.live(), a_127);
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
                        rt::temp!(t_129, Message);
                        rt::temp!(t_131, AssertHelper);
                        Message::ctor(t_129.p());
                        let a_130 = t_129.live() as *const Message;
                        AssertHelper::ctor(
                            t_131.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_131.live(), a_130);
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
                        rt::temp!(t_132, Message);
                        rt::temp!(t_134, AssertHelper);
                        Message::ctor(t_132.p());
                        let a_133 = t_132.live() as *const Message;
                        AssertHelper::ctor(
                            t_134.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_134.live(), a_133);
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
                        rt::temp!(t_135, Message);
                        rt::temp!(t_137, AssertHelper);
                        Message::ctor(t_135.p());
                        let a_136 = t_135.live() as *const Message;
                        AssertHelper::ctor(
                            t_137.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_137.live(), a_136);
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
                        rt::temp!(t_138, Message);
                        rt::temp!(t_140, AssertHelper);
                        Message::ctor(t_138.p());
                        let a_139 = t_138.live() as *const Message;
                        AssertHelper::ctor(
                            t_140.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_140.live(), a_139);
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
                        rt::temp!(t_141, Message);
                        rt::temp!(t_143, AssertHelper);
                        Message::ctor(t_141.p());
                        let a_142 = t_141.live() as *const Message;
                        AssertHelper::ctor(
                            t_143.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_143.live(), a_142);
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
                        rt::temp!(t_144, Message);
                        rt::temp!(t_146, AssertHelper);
                        Message::ctor(t_144.p());
                        let a_145 = t_144.live() as *const Message;
                        AssertHelper::ctor(
                            t_146.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_146.live(), a_145);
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
                        rt::temp!(t_147, Message);
                        rt::temp!(t_149, AssertHelper);
                        Message::ctor(t_147.p());
                        let a_148 = t_147.live() as *const Message;
                        AssertHelper::ctor(
                            t_149.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_149.live(), a_148);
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
                        rt::temp!(t_150, Message);
                        rt::temp!(t_152, AssertHelper);
                        Message::ctor(t_150.p());
                        let a_151 = t_150.live() as *const Message;
                        AssertHelper::ctor(
                            t_152.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_152.live(), a_151);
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
                        rt::temp!(t_153, Message);
                        rt::temp!(t_155, AssertHelper);
                        Message::ctor(t_153.p());
                        let a_154 = t_153.live() as *const Message;
                        AssertHelper::ctor(
                            t_155.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_155.live(), a_154);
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
                        rt::temp!(t_156, Message);
                        rt::temp!(t_158, AssertHelper);
                        Message::ctor(t_156.p());
                        let a_157 = t_156.live() as *const Message;
                        AssertHelper::ctor(
                            t_158.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_158.live(), a_157);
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
                        rt::temp!(t_159, Message);
                        rt::temp!(t_161, AssertHelper);
                        Message::ctor(t_159.p());
                        let a_160 = t_159.live() as *const Message;
                        AssertHelper::ctor(
                            t_161.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_161.live(), a_160);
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
                        rt::temp!(t_162, Message);
                        rt::temp!(t_164, AssertHelper);
                        Message::ctor(t_162.p());
                        let a_163 = t_162.live() as *const Message;
                        AssertHelper::ctor(
                            t_164.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_164.live(), a_163);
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
                        rt::temp!(t_165, Message);
                        rt::temp!(t_167, AssertHelper);
                        Message::ctor(t_165.p());
                        let a_166 = t_165.live() as *const Message;
                        AssertHelper::ctor(
                            t_167.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_167.live(), a_166);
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
                        rt::temp!(t_168, Message);
                        rt::temp!(t_170, AssertHelper);
                        Message::ctor(t_168.p());
                        let a_169 = t_168.live() as *const Message;
                        AssertHelper::ctor(
                            t_170.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_170.live(), a_169);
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
                        rt::temp!(t_171, Message);
                        rt::temp!(t_173, AssertHelper);
                        Message::ctor(t_171.p());
                        let a_172 = t_171.live() as *const Message;
                        AssertHelper::ctor(
                            t_173.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_173.live(), a_172);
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
                        rt::temp!(t_174, Message);
                        rt::temp!(t_176, AssertHelper);
                        Message::ctor(t_174.p());
                        let a_175 = t_174.live() as *const Message;
                        AssertHelper::ctor(
                            t_176.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_176.live(), a_175);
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
                        rt::temp!(t_177, Message);
                        rt::temp!(t_179, AssertHelper);
                        Message::ctor(t_177.p());
                        let a_178 = t_177.live() as *const Message;
                        AssertHelper::ctor(
                            t_179.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_179.live(), a_178);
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
                        rt::temp!(t_180, Message);
                        rt::temp!(t_182, AssertHelper);
                        Message::ctor(t_180.p());
                        let a_181 = t_180.live() as *const Message;
                        AssertHelper::ctor(
                            t_182.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_182.live(), a_181);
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
                        rt::temp!(t_183, Message);
                        rt::temp!(t_185, AssertHelper);
                        Message::ctor(t_183.p());
                        let a_184 = t_183.live() as *const Message;
                        AssertHelper::ctor(
                            t_185.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_185.live(), a_184);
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
                        rt::temp!(t_186, Message);
                        rt::temp!(t_188, AssertHelper);
                        Message::ctor(t_186.p());
                        let a_187 = t_186.live() as *const Message;
                        AssertHelper::ctor(
                            t_188.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_188.live(), a_187);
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
                        rt::temp!(t_189, Message);
                        rt::temp!(t_191, AssertHelper);
                        Message::ctor(t_189.p());
                        let a_190 = t_189.live() as *const Message;
                        AssertHelper::ctor(
                            t_191.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_191.live(), a_190);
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
                        rt::temp!(t_192, Message);
                        rt::temp!(t_194, AssertHelper);
                        Message::ctor(t_192.p());
                        let a_193 = t_192.live() as *const Message;
                        AssertHelper::ctor(
                            t_194.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_194.live(), a_193);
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
                        rt::temp!(t_195, Message);
                        rt::temp!(t_197, AssertHelper);
                        Message::ctor(t_195.p());
                        let a_196 = t_195.live() as *const Message;
                        AssertHelper::ctor(
                            t_197.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_197.live(), a_196);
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
                        rt::temp!(t_198, Message);
                        rt::temp!(t_200, AssertHelper);
                        Message::ctor(t_198.p());
                        let a_199 = t_198.live() as *const Message;
                        AssertHelper::ctor(
                            t_200.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_200.live(), a_199);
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
                        rt::temp!(t_201, Message);
                        rt::temp!(t_203, AssertHelper);
                        Message::ctor(t_201.p());
                        let a_202 = t_201.live() as *const Message;
                        AssertHelper::ctor(
                            t_203.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_203.live(), a_202);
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
                        rt::temp!(t_204, Message);
                        rt::temp!(t_206, AssertHelper);
                        Message::ctor(t_204.p());
                        let a_205 = t_204.live() as *const Message;
                        AssertHelper::ctor(
                            t_206.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_206.live(), a_205);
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
                        rt::temp!(t_207, Message);
                        rt::temp!(t_209, AssertHelper);
                        Message::ctor(t_207.p());
                        let a_208 = t_207.live() as *const Message;
                        AssertHelper::ctor(
                            t_209.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_209.live(), a_208);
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
                        rt::temp!(t_210, Message);
                        rt::temp!(t_212, AssertHelper);
                        Message::ctor(t_210.p());
                        let a_211 = t_210.live() as *const Message;
                        AssertHelper::ctor(
                            t_212.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_212.live(), a_211);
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
                        rt::temp!(t_213, Message);
                        rt::temp!(t_215, AssertHelper);
                        Message::ctor(t_213.p());
                        let a_214 = t_213.live() as *const Message;
                        AssertHelper::ctor(
                            t_215.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_215.live(), a_214);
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
                        rt::temp!(t_216, Message);
                        rt::temp!(t_218, AssertHelper);
                        Message::ctor(t_216.p());
                        let a_217 = t_216.live() as *const Message;
                        AssertHelper::ctor(
                            t_218.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_218.live(), a_217);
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
                        rt::temp!(t_219, Message);
                        rt::temp!(t_221, AssertHelper);
                        Message::ctor(t_219.p());
                        let a_220 = t_219.live() as *const Message;
                        AssertHelper::ctor(
                            t_221.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_221.live(), a_220);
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
                        rt::temp!(t_222, Message);
                        rt::temp!(t_224, AssertHelper);
                        Message::ctor(t_222.p());
                        let a_223 = t_222.live() as *const Message;
                        AssertHelper::ctor(
                            t_224.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_224.live(), a_223);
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
                        rt::temp!(t_225, Message);
                        rt::temp!(t_227, AssertHelper);
                        Message::ctor(t_225.p());
                        let a_226 = t_225.live() as *const Message;
                        AssertHelper::ctor(
                            t_227.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_227.live(), a_226);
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
                        rt::temp!(t_228, Message);
                        rt::temp!(t_230, AssertHelper);
                        Message::ctor(t_228.p());
                        let a_229 = t_228.live() as *const Message;
                        AssertHelper::ctor(
                            t_230.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_230.live(), a_229);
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
                        rt::temp!(t_231, Message);
                        rt::temp!(t_233, AssertHelper);
                        Message::ctor(t_231.p());
                        let a_232 = t_231.live() as *const Message;
                        AssertHelper::ctor(
                            t_233.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_233.live(), a_232);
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
                        rt::temp!(t_234, Message);
                        rt::temp!(t_236, AssertHelper);
                        Message::ctor(t_234.p());
                        let a_235 = t_234.live() as *const Message;
                        AssertHelper::ctor(
                            t_236.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_236.live(), a_235);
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
                        rt::temp!(t_237, Message);
                        rt::temp!(t_239, AssertHelper);
                        Message::ctor(t_237.p());
                        let a_238 = t_237.live() as *const Message;
                        AssertHelper::ctor(
                            t_239.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_239.live(), a_238);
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
                        rt::temp!(t_240, Message);
                        rt::temp!(t_242, AssertHelper);
                        Message::ctor(t_240.p());
                        let a_241 = t_240.live() as *const Message;
                        AssertHelper::ctor(
                            t_242.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_242.live(), a_241);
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
                        rt::temp!(t_243, Message);
                        rt::temp!(t_245, AssertHelper);
                        Message::ctor(t_243.p());
                        let a_244 = t_243.live() as *const Message;
                        AssertHelper::ctor(
                            t_245.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_245.live(), a_244);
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
                        rt::temp!(t_246, Message);
                        rt::temp!(t_248, AssertHelper);
                        Message::ctor(t_246.p());
                        let a_247 = t_246.live() as *const Message;
                        AssertHelper::ctor(
                            t_248.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_248.live(), a_247);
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
                        rt::temp!(t_249, Message);
                        rt::temp!(t_251, AssertHelper);
                        Message::ctor(t_249.p());
                        let a_250 = t_249.live() as *const Message;
                        AssertHelper::ctor(
                            t_251.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_251.live(), a_250);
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
                        rt::temp!(t_252, Message);
                        rt::temp!(t_254, AssertHelper);
                        Message::ctor(t_252.p());
                        let a_253 = t_252.live() as *const Message;
                        AssertHelper::ctor(
                            t_254.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_254.live(), a_253);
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
                        rt::temp!(t_255, Message);
                        rt::temp!(t_257, AssertHelper);
                        Message::ctor(t_255.p());
                        let a_256 = t_255.live() as *const Message;
                        AssertHelper::ctor(
                            t_257.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_257.live(), a_256);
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
                        rt::temp!(t_258, Message);
                        rt::temp!(t_260, AssertHelper);
                        Message::ctor(t_258.p());
                        let a_259 = t_258.live() as *const Message;
                        AssertHelper::ctor(
                            t_260.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_260.live(), a_259);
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
                        rt::temp!(t_261, Message);
                        rt::temp!(t_263, AssertHelper);
                        Message::ctor(t_261.p());
                        let a_262 = t_261.live() as *const Message;
                        AssertHelper::ctor(
                            t_263.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_263.live(), a_262);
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
                        rt::temp!(t_264, Message);
                        rt::temp!(t_266, AssertHelper);
                        Message::ctor(t_264.p());
                        let a_265 = t_264.live() as *const Message;
                        AssertHelper::ctor(
                            t_266.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_266.live(), a_265);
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
                        rt::temp!(t_267, Message);
                        rt::temp!(t_269, AssertHelper);
                        Message::ctor(t_267.p());
                        let a_268 = t_267.live() as *const Message;
                        AssertHelper::ctor(
                            t_269.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_269.live(), a_268);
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
                        rt::temp!(t_270, Message);
                        rt::temp!(t_272, AssertHelper);
                        Message::ctor(t_270.p());
                        let a_271 = t_270.live() as *const Message;
                        AssertHelper::ctor(
                            t_272.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_272.live(), a_271);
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
                        rt::temp!(t_273, Message);
                        rt::temp!(t_275, AssertHelper);
                        Message::ctor(t_273.p());
                        let a_274 = t_273.live() as *const Message;
                        AssertHelper::ctor(
                            t_275.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_275.live(), a_274);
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
                        rt::temp!(t_276, Message);
                        rt::temp!(t_278, AssertHelper);
                        Message::ctor(t_276.p());
                        let a_277 = t_276.live() as *const Message;
                        AssertHelper::ctor(
                            t_278.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_278.live(), a_277);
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
                        rt::temp!(t_279, Message);
                        rt::temp!(t_281, AssertHelper);
                        Message::ctor(t_279.p());
                        let a_280 = t_279.live() as *const Message;
                        AssertHelper::ctor(
                            t_281.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_281.live(), a_280);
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
                        rt::temp!(t_282, Message);
                        rt::temp!(t_284, AssertHelper);
                        Message::ctor(t_282.p());
                        let a_283 = t_282.live() as *const Message;
                        AssertHelper::ctor(
                            t_284.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_284.live(), a_283);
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
                        rt::temp!(t_285, Message);
                        rt::temp!(t_287, AssertHelper);
                        Message::ctor(t_285.p());
                        let a_286 = t_285.live() as *const Message;
                        AssertHelper::ctor(
                            t_287.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_287.live(), a_286);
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
                        rt::temp!(t_288, Message);
                        rt::temp!(t_290, AssertHelper);
                        Message::ctor(t_288.p());
                        let a_289 = t_288.live() as *const Message;
                        AssertHelper::ctor(
                            t_290.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_290.live(), a_289);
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
                        rt::temp!(t_291, Message);
                        rt::temp!(t_293, AssertHelper);
                        Message::ctor(t_291.p());
                        let a_292 = t_291.live() as *const Message;
                        AssertHelper::ctor(
                            t_293.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_293.live(), a_292);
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
                        rt::temp!(t_294, Message);
                        rt::temp!(t_296, AssertHelper);
                        Message::ctor(t_294.p());
                        let a_295 = t_294.live() as *const Message;
                        AssertHelper::ctor(
                            t_296.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_296.live(), a_295);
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
                        rt::temp!(t_297, Message);
                        rt::temp!(t_299, AssertHelper);
                        Message::ctor(t_297.p());
                        let a_298 = t_297.live() as *const Message;
                        AssertHelper::ctor(
                            t_299.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_299.live(), a_298);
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
                        rt::temp!(t_300, Message);
                        rt::temp!(t_302, AssertHelper);
                        Message::ctor(t_300.p());
                        let a_301 = t_300.live() as *const Message;
                        AssertHelper::ctor(
                            t_302.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_302.live(), a_301);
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
                        rt::temp!(t_303, Message);
                        rt::temp!(t_305, AssertHelper);
                        Message::ctor(t_303.p());
                        let a_304 = t_303.live() as *const Message;
                        AssertHelper::ctor(
                            t_305.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_305.live(), a_304);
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
                        rt::temp!(t_306, Message);
                        rt::temp!(t_308, AssertHelper);
                        Message::ctor(t_306.p());
                        let a_307 = t_306.live() as *const Message;
                        AssertHelper::ctor(
                            t_308.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_308.live(), a_307);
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
                        rt::temp!(t_309, Message);
                        rt::temp!(t_311, AssertHelper);
                        Message::ctor(t_309.p());
                        let a_310 = t_309.live() as *const Message;
                        AssertHelper::ctor(
                            t_311.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_311.live(), a_310);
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
                        rt::temp!(t_312, Message);
                        rt::temp!(t_314, AssertHelper);
                        Message::ctor(t_312.p());
                        let a_313 = t_312.live() as *const Message;
                        AssertHelper::ctor(
                            t_314.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_314.live(), a_313);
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
                        rt::temp!(t_315, Message);
                        rt::temp!(t_317, AssertHelper);
                        Message::ctor(t_315.p());
                        let a_316 = t_315.live() as *const Message;
                        AssertHelper::ctor(
                            t_317.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_317.live(), a_316);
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
                        rt::temp!(t_318, Message);
                        rt::temp!(t_320, AssertHelper);
                        Message::ctor(t_318.p());
                        let a_319 = t_318.live() as *const Message;
                        AssertHelper::ctor(
                            t_320.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_320.live(), a_319);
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
                        rt::temp!(t_321, Message);
                        rt::temp!(t_323, AssertHelper);
                        Message::ctor(t_321.p());
                        let a_322 = t_321.live() as *const Message;
                        AssertHelper::ctor(
                            t_323.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_323.live(), a_322);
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
                        rt::temp!(t_324, Message);
                        rt::temp!(t_326, AssertHelper);
                        Message::ctor(t_324.p());
                        let a_325 = t_324.live() as *const Message;
                        AssertHelper::ctor(
                            t_326.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_326.live(), a_325);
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
                        rt::temp!(t_327, Message);
                        rt::temp!(t_329, AssertHelper);
                        Message::ctor(t_327.p());
                        let a_328 = t_327.live() as *const Message;
                        AssertHelper::ctor(
                            t_329.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_329.live(), a_328);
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
                        rt::temp!(t_330, Message);
                        rt::temp!(t_332, AssertHelper);
                        Message::ctor(t_330.p());
                        let a_331 = t_330.live() as *const Message;
                        AssertHelper::ctor(
                            t_332.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_332.live(), a_331);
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
                        rt::temp!(t_333, Message);
                        rt::temp!(t_335, AssertHelper);
                        Message::ctor(t_333.p());
                        let a_334 = t_333.live() as *const Message;
                        AssertHelper::ctor(
                            t_335.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_335.live(), a_334);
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
                        rt::temp!(t_336, Message);
                        rt::temp!(t_338, AssertHelper);
                        Message::ctor(t_336.p());
                        let a_337 = t_336.live() as *const Message;
                        AssertHelper::ctor(
                            t_338.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_338.live(), a_337);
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
                        rt::temp!(t_339, Message);
                        rt::temp!(t_341, AssertHelper);
                        Message::ctor(t_339.p());
                        let a_340 = t_339.live() as *const Message;
                        AssertHelper::ctor(
                            t_341.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_341.live(), a_340);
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
                        rt::temp!(t_342, Message);
                        rt::temp!(t_344, AssertHelper);
                        Message::ctor(t_342.p());
                        let a_343 = t_342.live() as *const Message;
                        AssertHelper::ctor(
                            t_344.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_344.live(), a_343);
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
                        rt::temp!(t_345, Message);
                        rt::temp!(t_347, AssertHelper);
                        Message::ctor(t_345.p());
                        let a_346 = t_345.live() as *const Message;
                        AssertHelper::ctor(
                            t_347.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_347.live(), a_346);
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
                        rt::temp!(t_348, Message);
                        rt::temp!(t_350, AssertHelper);
                        Message::ctor(t_348.p());
                        let a_349 = t_348.live() as *const Message;
                        AssertHelper::ctor(
                            t_350.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_350.live(), a_349);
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
                        rt::temp!(t_351, Message);
                        rt::temp!(t_353, AssertHelper);
                        Message::ctor(t_351.p());
                        let a_352 = t_351.live() as *const Message;
                        AssertHelper::ctor(
                            t_353.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_353.live(), a_352);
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
                        rt::temp!(t_354, Message);
                        rt::temp!(t_356, AssertHelper);
                        Message::ctor(t_354.p());
                        let a_355 = t_354.live() as *const Message;
                        AssertHelper::ctor(
                            t_356.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_356.live(), a_355);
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
                        rt::temp!(t_357, Message);
                        rt::temp!(t_359, AssertHelper);
                        Message::ctor(t_357.p());
                        let a_358 = t_357.live() as *const Message;
                        AssertHelper::ctor(
                            t_359.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_359.live(), a_358);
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
                        rt::temp!(t_360, Message);
                        rt::temp!(t_362, AssertHelper);
                        Message::ctor(t_360.p());
                        let a_361 = t_360.live() as *const Message;
                        AssertHelper::ctor(
                            t_362.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_362.live(), a_361);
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
                        rt::temp!(t_363, Message);
                        rt::temp!(t_365, AssertHelper);
                        Message::ctor(t_363.p());
                        let a_364 = t_363.live() as *const Message;
                        AssertHelper::ctor(
                            t_365.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_365.live(), a_364);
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
                        rt::temp!(t_366, Message);
                        rt::temp!(t_368, AssertHelper);
                        Message::ctor(t_366.p());
                        let a_367 = t_366.live() as *const Message;
                        AssertHelper::ctor(
                            t_368.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_368.live(), a_367);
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
                        rt::temp!(t_369, Message);
                        rt::temp!(t_371, AssertHelper);
                        Message::ctor(t_369.p());
                        let a_370 = t_369.live() as *const Message;
                        AssertHelper::ctor(
                            t_371.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_371.live(), a_370);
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
                        rt::temp!(t_372, Message);
                        rt::temp!(t_374, AssertHelper);
                        Message::ctor(t_372.p());
                        let a_373 = t_372.live() as *const Message;
                        AssertHelper::ctor(
                            t_374.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_374.live(), a_373);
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
                        rt::temp!(t_375, Message);
                        rt::temp!(t_377, AssertHelper);
                        Message::ctor(t_375.p());
                        let a_376 = t_375.live() as *const Message;
                        AssertHelper::ctor(
                            t_377.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_377.live(), a_376);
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
                        rt::temp!(t_378, Message);
                        rt::temp!(t_380, AssertHelper);
                        Message::ctor(t_378.p());
                        let a_379 = t_378.live() as *const Message;
                        AssertHelper::ctor(
                            t_380.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_380.live(), a_379);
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
                        rt::temp!(t_381, Message);
                        rt::temp!(t_383, AssertHelper);
                        Message::ctor(t_381.p());
                        let a_382 = t_381.live() as *const Message;
                        AssertHelper::ctor(
                            t_383.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_383.live(), a_382);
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
                        rt::temp!(t_384, Message);
                        rt::temp!(t_386, AssertHelper);
                        Message::ctor(t_384.p());
                        let a_385 = t_384.live() as *const Message;
                        AssertHelper::ctor(
                            t_386.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_386.live(), a_385);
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
                        rt::temp!(t_387, Message);
                        rt::temp!(t_389, AssertHelper);
                        Message::ctor(t_387.p());
                        let a_388 = t_387.live() as *const Message;
                        AssertHelper::ctor(
                            t_389.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_389.live(), a_388);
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
                        rt::temp!(t_390, Message);
                        rt::temp!(t_392, AssertHelper);
                        Message::ctor(t_390.p());
                        let a_391 = t_390.live() as *const Message;
                        AssertHelper::ctor(
                            t_392.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_392.live(), a_391);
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
                        rt::temp!(t_393, Message);
                        rt::temp!(t_395, AssertHelper);
                        Message::ctor(t_393.p());
                        let a_394 = t_393.live() as *const Message;
                        AssertHelper::ctor(
                            t_395.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_395.live(), a_394);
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
                        rt::temp!(t_396, Message);
                        rt::temp!(t_398, AssertHelper);
                        Message::ctor(t_396.p());
                        let a_397 = t_396.live() as *const Message;
                        AssertHelper::ctor(
                            t_398.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_398.live(), a_397);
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
                        rt::temp!(t_399, Message);
                        rt::temp!(t_401, AssertHelper);
                        Message::ctor(t_399.p());
                        let a_400 = t_399.live() as *const Message;
                        AssertHelper::ctor(
                            t_401.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_401.live(), a_400);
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
                        rt::temp!(t_402, Message);
                        rt::temp!(t_404, AssertHelper);
                        Message::ctor(t_402.p());
                        let a_403 = t_402.live() as *const Message;
                        AssertHelper::ctor(
                            t_404.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_404.live(), a_403);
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
                        rt::temp!(t_405, Message);
                        rt::temp!(t_407, AssertHelper);
                        Message::ctor(t_405.p());
                        let a_406 = t_405.live() as *const Message;
                        AssertHelper::ctor(
                            t_407.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_407.live(), a_406);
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
                        rt::temp!(t_408, Message);
                        rt::temp!(t_410, AssertHelper);
                        Message::ctor(t_408.p());
                        let a_409 = t_408.live() as *const Message;
                        AssertHelper::ctor(
                            t_410.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_410.live(), a_409);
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
                        rt::temp!(t_411, Message);
                        rt::temp!(t_413, AssertHelper);
                        Message::ctor(t_411.p());
                        let a_412 = t_411.live() as *const Message;
                        AssertHelper::ctor(
                            t_413.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_413.live(), a_412);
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
                        rt::temp!(t_414, Message);
                        rt::temp!(t_416, AssertHelper);
                        Message::ctor(t_414.p());
                        let a_415 = t_414.live() as *const Message;
                        AssertHelper::ctor(
                            t_416.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_416.live(), a_415);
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
                        rt::temp!(t_417, Message);
                        rt::temp!(t_419, AssertHelper);
                        Message::ctor(t_417.p());
                        let a_418 = t_417.live() as *const Message;
                        AssertHelper::ctor(
                            t_419.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_419.live(), a_418);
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
                        rt::temp!(t_420, Message);
                        rt::temp!(t_422, AssertHelper);
                        Message::ctor(t_420.p());
                        let a_421 = t_420.live() as *const Message;
                        AssertHelper::ctor(
                            t_422.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_422.live(), a_421);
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
                        rt::temp!(t_423, Message);
                        rt::temp!(t_425, AssertHelper);
                        Message::ctor(t_423.p());
                        let a_424 = t_423.live() as *const Message;
                        AssertHelper::ctor(
                            t_425.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_425.live(), a_424);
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
                        rt::temp!(t_426, Message);
                        rt::temp!(t_428, AssertHelper);
                        Message::ctor(t_426.p());
                        let a_427 = t_426.live() as *const Message;
                        AssertHelper::ctor(
                            t_428.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_428.live(), a_427);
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
                        rt::temp!(t_429, Message);
                        rt::temp!(t_431, AssertHelper);
                        Message::ctor(t_429.p());
                        let a_430 = t_429.live() as *const Message;
                        AssertHelper::ctor(
                            t_431.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_431.live(), a_430);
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
                        rt::temp!(t_432, Message);
                        rt::temp!(t_434, AssertHelper);
                        Message::ctor(t_432.p());
                        let a_433 = t_432.live() as *const Message;
                        AssertHelper::ctor(
                            t_434.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_434.live(), a_433);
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
                        rt::temp!(t_435, Message);
                        rt::temp!(t_437, AssertHelper);
                        Message::ctor(t_435.p());
                        let a_436 = t_435.live() as *const Message;
                        AssertHelper::ctor(
                            t_437.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_437.live(), a_436);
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
                        rt::temp!(t_438, Message);
                        rt::temp!(t_440, AssertHelper);
                        Message::ctor(t_438.p());
                        let a_439 = t_438.live() as *const Message;
                        AssertHelper::ctor(
                            t_440.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_440.live(), a_439);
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
                        rt::temp!(t_441, Message);
                        rt::temp!(t_443, AssertHelper);
                        Message::ctor(t_441.p());
                        let a_442 = t_441.live() as *const Message;
                        AssertHelper::ctor(
                            t_443.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_443.live(), a_442);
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
                        rt::temp!(t_444, Message);
                        rt::temp!(t_446, AssertHelper);
                        Message::ctor(t_444.p());
                        let a_445 = t_444.live() as *const Message;
                        AssertHelper::ctor(
                            t_446.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_446.live(), a_445);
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
                        rt::temp!(t_447, Message);
                        rt::temp!(t_449, AssertHelper);
                        Message::ctor(t_447.p());
                        let a_448 = t_447.live() as *const Message;
                        AssertHelper::ctor(
                            t_449.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_449.live(), a_448);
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
                        rt::temp!(t_450, Message);
                        rt::temp!(t_452, AssertHelper);
                        Message::ctor(t_450.p());
                        let a_451 = t_450.live() as *const Message;
                        AssertHelper::ctor(
                            t_452.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_452.live(), a_451);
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
                        rt::temp!(t_453, Message);
                        rt::temp!(t_455, AssertHelper);
                        Message::ctor(t_453.p());
                        let a_454 = t_453.live() as *const Message;
                        AssertHelper::ctor(
                            t_455.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_455.live(), a_454);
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
                        rt::temp!(t_456, Message);
                        rt::temp!(t_458, AssertHelper);
                        Message::ctor(t_456.p());
                        let a_457 = t_456.live() as *const Message;
                        AssertHelper::ctor(
                            t_458.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_458.live(), a_457);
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
                        rt::temp!(t_459, Message);
                        rt::temp!(t_461, AssertHelper);
                        Message::ctor(t_459.p());
                        let a_460 = t_459.live() as *const Message;
                        AssertHelper::ctor(
                            t_461.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_461.live(), a_460);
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
                        rt::temp!(t_462, Message);
                        rt::temp!(t_464, AssertHelper);
                        Message::ctor(t_462.p());
                        let a_463 = t_462.live() as *const Message;
                        AssertHelper::ctor(
                            t_464.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_464.live(), a_463);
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
                        rt::temp!(t_465, Message);
                        rt::temp!(t_467, AssertHelper);
                        Message::ctor(t_465.p());
                        let a_466 = t_465.live() as *const Message;
                        AssertHelper::ctor(
                            t_467.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_467.live(), a_466);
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
                        rt::temp!(t_468, Message);
                        rt::temp!(t_470, AssertHelper);
                        Message::ctor(t_468.p());
                        let a_469 = t_468.live() as *const Message;
                        AssertHelper::ctor(
                            t_470.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_470.live(), a_469);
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
                        rt::temp!(t_471, Message);
                        rt::temp!(t_473, AssertHelper);
                        Message::ctor(t_471.p());
                        let a_472 = t_471.live() as *const Message;
                        AssertHelper::ctor(
                            t_473.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_473.live(), a_472);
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
                        rt::temp!(t_474, Message);
                        rt::temp!(t_476, AssertHelper);
                        Message::ctor(t_474.p());
                        let a_475 = t_474.live() as *const Message;
                        AssertHelper::ctor(
                            t_476.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_476.live(), a_475);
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
                        rt::temp!(t_477, Message);
                        rt::temp!(t_479, AssertHelper);
                        Message::ctor(t_477.p());
                        let a_478 = t_477.live() as *const Message;
                        AssertHelper::ctor(
                            t_479.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_479.live(), a_478);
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
                        rt::temp!(t_480, Message);
                        rt::temp!(t_482, AssertHelper);
                        Message::ctor(t_480.p());
                        let a_481 = t_480.live() as *const Message;
                        AssertHelper::ctor(
                            t_482.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_482.live(), a_481);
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
                        rt::temp!(t_483, Message);
                        rt::temp!(t_485, AssertHelper);
                        Message::ctor(t_483.p());
                        let a_484 = t_483.live() as *const Message;
                        AssertHelper::ctor(
                            t_485.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_485.live(), a_484);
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
                        rt::temp!(t_486, Message);
                        rt::temp!(t_488, AssertHelper);
                        Message::ctor(t_486.p());
                        let a_487 = t_486.live() as *const Message;
                        AssertHelper::ctor(
                            t_488.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_488.live(), a_487);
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
                        rt::temp!(t_489, Message);
                        rt::temp!(t_491, AssertHelper);
                        Message::ctor(t_489.p());
                        let a_490 = t_489.live() as *const Message;
                        AssertHelper::ctor(
                            t_491.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_491.live(), a_490);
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
                        rt::temp!(t_492, Message);
                        rt::temp!(t_494, AssertHelper);
                        Message::ctor(t_492.p());
                        let a_493 = t_492.live() as *const Message;
                        AssertHelper::ctor(
                            t_494.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_494.live(), a_493);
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
                        rt::temp!(t_495, Message);
                        rt::temp!(t_497, AssertHelper);
                        Message::ctor(t_495.p());
                        let a_496 = t_495.live() as *const Message;
                        AssertHelper::ctor(
                            t_497.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_497.live(), a_496);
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
                        rt::temp!(t_498, Message);
                        rt::temp!(t_500, AssertHelper);
                        Message::ctor(t_498.p());
                        let a_499 = t_498.live() as *const Message;
                        AssertHelper::ctor(
                            t_500.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_500.live(), a_499);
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
                        rt::temp!(t_501, Message);
                        rt::temp!(t_503, AssertHelper);
                        Message::ctor(t_501.p());
                        let a_502 = t_501.live() as *const Message;
                        AssertHelper::ctor(
                            t_503.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_503.live(), a_502);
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
                        rt::temp!(t_504, Message);
                        rt::temp!(t_506, AssertHelper);
                        Message::ctor(t_504.p());
                        let a_505 = t_504.live() as *const Message;
                        AssertHelper::ctor(
                            t_506.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_506.live(), a_505);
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
                        rt::temp!(t_507, Message);
                        rt::temp!(t_509, AssertHelper);
                        Message::ctor(t_507.p());
                        let a_508 = t_507.live() as *const Message;
                        AssertHelper::ctor(
                            t_509.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_509.live(), a_508);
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
                        rt::temp!(t_510, Message);
                        rt::temp!(t_512, AssertHelper);
                        Message::ctor(t_510.p());
                        let a_511 = t_510.live() as *const Message;
                        AssertHelper::ctor(
                            t_512.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_512.live(), a_511);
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
                        rt::temp!(t_513, Message);
                        rt::temp!(t_515, AssertHelper);
                        Message::ctor(t_513.p());
                        let a_514 = t_513.live() as *const Message;
                        AssertHelper::ctor(
                            t_515.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_515.live(), a_514);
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
                        rt::temp!(t_516, Message);
                        rt::temp!(t_518, AssertHelper);
                        Message::ctor(t_516.p());
                        let a_517 = t_516.live() as *const Message;
                        AssertHelper::ctor(
                            t_518.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_518.live(), a_517);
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
                        rt::temp!(t_519, Message);
                        rt::temp!(t_521, AssertHelper);
                        Message::ctor(t_519.p());
                        let a_520 = t_519.live() as *const Message;
                        AssertHelper::ctor(
                            t_521.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_521.live(), a_520);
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
                        rt::temp!(t_522, Message);
                        rt::temp!(t_524, AssertHelper);
                        Message::ctor(t_522.p());
                        let a_523 = t_522.live() as *const Message;
                        AssertHelper::ctor(
                            t_524.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_524.live(), a_523);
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
                        rt::temp!(t_525, Message);
                        rt::temp!(t_527, AssertHelper);
                        Message::ctor(t_525.p());
                        let a_526 = t_525.live() as *const Message;
                        AssertHelper::ctor(
                            t_527.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_527.live(), a_526);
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
                        rt::temp!(t_528, Message);
                        rt::temp!(t_530, AssertHelper);
                        Message::ctor(t_528.p());
                        let a_529 = t_528.live() as *const Message;
                        AssertHelper::ctor(
                            t_530.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_530.live(), a_529);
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
                        rt::temp!(t_531, Message);
                        rt::temp!(t_533, AssertHelper);
                        Message::ctor(t_531.p());
                        let a_532 = t_531.live() as *const Message;
                        AssertHelper::ctor(
                            t_533.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_533.live(), a_532);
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
                        rt::temp!(t_534, Message);
                        rt::temp!(t_536, AssertHelper);
                        Message::ctor(t_534.p());
                        let a_535 = t_534.live() as *const Message;
                        AssertHelper::ctor(
                            t_536.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_536.live(), a_535);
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
                        rt::temp!(t_537, Message);
                        rt::temp!(t_539, AssertHelper);
                        Message::ctor(t_537.p());
                        let a_538 = t_537.live() as *const Message;
                        AssertHelper::ctor(
                            t_539.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_539.live(), a_538);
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
                        rt::temp!(t_540, Message);
                        rt::temp!(t_542, AssertHelper);
                        Message::ctor(t_540.p());
                        let a_541 = t_540.live() as *const Message;
                        AssertHelper::ctor(
                            t_542.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_542.live(), a_541);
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
                        rt::temp!(t_543, Message);
                        rt::temp!(t_545, AssertHelper);
                        Message::ctor(t_543.p());
                        let a_544 = t_543.live() as *const Message;
                        AssertHelper::ctor(
                            t_545.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_545.live(), a_544);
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
                        rt::temp!(t_546, Message);
                        rt::temp!(t_548, AssertHelper);
                        Message::ctor(t_546.p());
                        let a_547 = t_546.live() as *const Message;
                        AssertHelper::ctor(
                            t_548.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_548.live(), a_547);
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
                        rt::temp!(t_549, Message);
                        rt::temp!(t_551, AssertHelper);
                        Message::ctor(t_549.p());
                        let a_550 = t_549.live() as *const Message;
                        AssertHelper::ctor(
                            t_551.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_551.live(), a_550);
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
                        rt::temp!(t_552, Message);
                        rt::temp!(t_554, AssertHelper);
                        Message::ctor(t_552.p());
                        let a_553 = t_552.live() as *const Message;
                        AssertHelper::ctor(
                            t_554.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_554.live(), a_553);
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
                        rt::temp!(t_555, Message);
                        rt::temp!(t_557, AssertHelper);
                        Message::ctor(t_555.p());
                        let a_556 = t_555.live() as *const Message;
                        AssertHelper::ctor(
                            t_557.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_557.live(), a_556);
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
                        rt::temp!(t_558, Message);
                        rt::temp!(t_560, AssertHelper);
                        Message::ctor(t_558.p());
                        let a_559 = t_558.live() as *const Message;
                        AssertHelper::ctor(
                            t_560.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_560.live(), a_559);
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
                        rt::temp!(t_561, Message);
                        rt::temp!(t_563, AssertHelper);
                        Message::ctor(t_561.p());
                        let a_562 = t_561.live() as *const Message;
                        AssertHelper::ctor(
                            t_563.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_563.live(), a_562);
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
                        rt::temp!(t_564, Message);
                        rt::temp!(t_566, AssertHelper);
                        Message::ctor(t_564.p());
                        let a_565 = t_564.live() as *const Message;
                        AssertHelper::ctor(
                            t_566.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_566.live(), a_565);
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
                        rt::temp!(t_567, Message);
                        rt::temp!(t_569, AssertHelper);
                        Message::ctor(t_567.p());
                        let a_568 = t_567.live() as *const Message;
                        AssertHelper::ctor(
                            t_569.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_569.live(), a_568);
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
                        rt::temp!(t_570, Message);
                        rt::temp!(t_572, AssertHelper);
                        Message::ctor(t_570.p());
                        let a_571 = t_570.live() as *const Message;
                        AssertHelper::ctor(
                            t_572.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_572.live(), a_571);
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
                        rt::temp!(t_573, Message);
                        rt::temp!(t_575, AssertHelper);
                        Message::ctor(t_573.p());
                        let a_574 = t_573.live() as *const Message;
                        AssertHelper::ctor(
                            t_575.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_575.live(), a_574);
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
                        rt::temp!(t_576, Message);
                        rt::temp!(t_578, AssertHelper);
                        Message::ctor(t_576.p());
                        let a_577 = t_576.live() as *const Message;
                        AssertHelper::ctor(
                            t_578.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_578.live(), a_577);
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
                        rt::temp!(t_579, Message);
                        rt::temp!(t_581, AssertHelper);
                        Message::ctor(t_579.p());
                        let a_580 = t_579.live() as *const Message;
                        AssertHelper::ctor(
                            t_581.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_581.live(), a_580);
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
                        rt::temp!(t_582, Message);
                        rt::temp!(t_584, AssertHelper);
                        Message::ctor(t_582.p());
                        let a_583 = t_582.live() as *const Message;
                        AssertHelper::ctor(
                            t_584.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_584.live(), a_583);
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
                        rt::temp!(t_585, Message);
                        rt::temp!(t_587, AssertHelper);
                        Message::ctor(t_585.p());
                        let a_586 = t_585.live() as *const Message;
                        AssertHelper::ctor(
                            t_587.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_587.live(), a_586);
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
                        rt::temp!(t_588, Message);
                        rt::temp!(t_590, AssertHelper);
                        Message::ctor(t_588.p());
                        let a_589 = t_588.live() as *const Message;
                        AssertHelper::ctor(
                            t_590.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_590.live(), a_589);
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
                        rt::temp!(t_591, Message);
                        rt::temp!(t_593, AssertHelper);
                        Message::ctor(t_591.p());
                        let a_592 = t_591.live() as *const Message;
                        AssertHelper::ctor(
                            t_593.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_593.live(), a_592);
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
                        rt::temp!(t_594, Message);
                        rt::temp!(t_596, AssertHelper);
                        Message::ctor(t_594.p());
                        let a_595 = t_594.live() as *const Message;
                        AssertHelper::ctor(
                            t_596.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_596.live(), a_595);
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
                        rt::temp!(t_597, Message);
                        rt::temp!(t_599, AssertHelper);
                        Message::ctor(t_597.p());
                        let a_598 = t_597.live() as *const Message;
                        AssertHelper::ctor(
                            t_599.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_599.live(), a_598);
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
                        rt::temp!(t_600, Message);
                        rt::temp!(t_602, AssertHelper);
                        Message::ctor(t_600.p());
                        let a_601 = t_600.live() as *const Message;
                        AssertHelper::ctor(
                            t_602.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_602.live(), a_601);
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
                        rt::temp!(t_603, Message);
                        rt::temp!(t_605, AssertHelper);
                        Message::ctor(t_603.p());
                        let a_604 = t_603.live() as *const Message;
                        AssertHelper::ctor(
                            t_605.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_605.live(), a_604);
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
                        rt::temp!(t_606, Message);
                        rt::temp!(t_608, AssertHelper);
                        Message::ctor(t_606.p());
                        let a_607 = t_606.live() as *const Message;
                        AssertHelper::ctor(
                            t_608.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_608.live(), a_607);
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
                        rt::temp!(t_609, Message);
                        rt::temp!(t_611, AssertHelper);
                        Message::ctor(t_609.p());
                        let a_610 = t_609.live() as *const Message;
                        AssertHelper::ctor(
                            t_611.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_611.live(), a_610);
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
                        rt::temp!(t_612, Message);
                        rt::temp!(t_614, AssertHelper);
                        Message::ctor(t_612.p());
                        let a_613 = t_612.live() as *const Message;
                        AssertHelper::ctor(
                            t_614.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_614.live(), a_613);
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
                        rt::temp!(t_615, Message);
                        rt::temp!(t_617, AssertHelper);
                        Message::ctor(t_615.p());
                        let a_616 = t_615.live() as *const Message;
                        AssertHelper::ctor(
                            t_617.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_617.live(), a_616);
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
                        rt::temp!(t_618, Message);
                        rt::temp!(t_620, AssertHelper);
                        Message::ctor(t_618.p());
                        let a_619 = t_618.live() as *const Message;
                        AssertHelper::ctor(
                            t_620.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_620.live(), a_619);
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
                        rt::temp!(t_621, Message);
                        rt::temp!(t_623, AssertHelper);
                        Message::ctor(t_621.p());
                        let a_622 = t_621.live() as *const Message;
                        AssertHelper::ctor(
                            t_623.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_623.live(), a_622);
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
                        rt::temp!(t_624, Message);
                        rt::temp!(t_626, AssertHelper);
                        Message::ctor(t_624.p());
                        let a_625 = t_624.live() as *const Message;
                        AssertHelper::ctor(
                            t_626.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_626.live(), a_625);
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
                        rt::temp!(t_627, Message);
                        rt::temp!(t_629, AssertHelper);
                        Message::ctor(t_627.p());
                        let a_628 = t_627.live() as *const Message;
                        AssertHelper::ctor(
                            t_629.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_629.live(), a_628);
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
                        rt::temp!(t_630, Message);
                        rt::temp!(t_632, AssertHelper);
                        Message::ctor(t_630.p());
                        let a_631 = t_630.live() as *const Message;
                        AssertHelper::ctor(
                            t_632.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_632.live(), a_631);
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
                        rt::temp!(t_633, Message);
                        rt::temp!(t_635, AssertHelper);
                        Message::ctor(t_633.p());
                        let a_634 = t_633.live() as *const Message;
                        AssertHelper::ctor(
                            t_635.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_635.live(), a_634);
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
                        rt::temp!(t_636, Message);
                        rt::temp!(t_638, AssertHelper);
                        Message::ctor(t_636.p());
                        let a_637 = t_636.live() as *const Message;
                        AssertHelper::ctor(
                            t_638.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_638.live(), a_637);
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
                        rt::temp!(t_639, Message);
                        rt::temp!(t_641, AssertHelper);
                        Message::ctor(t_639.p());
                        let a_640 = t_639.live() as *const Message;
                        AssertHelper::ctor(
                            t_641.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_641.live(), a_640);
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
                        rt::temp!(t_642, Message);
                        rt::temp!(t_644, AssertHelper);
                        Message::ctor(t_642.p());
                        let a_643 = t_642.live() as *const Message;
                        AssertHelper::ctor(
                            t_644.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_644.live(), a_643);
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
                        rt::temp!(t_645, Message);
                        rt::temp!(t_647, AssertHelper);
                        Message::ctor(t_645.p());
                        let a_646 = t_645.live() as *const Message;
                        AssertHelper::ctor(
                            t_647.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_647.live(), a_646);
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
                        rt::temp!(t_648, Message);
                        rt::temp!(t_650, AssertHelper);
                        Message::ctor(t_648.p());
                        let a_649 = t_648.live() as *const Message;
                        AssertHelper::ctor(
                            t_650.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_650.live(), a_649);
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
                        rt::temp!(t_651, Message);
                        rt::temp!(t_653, AssertHelper);
                        Message::ctor(t_651.p());
                        let a_652 = t_651.live() as *const Message;
                        AssertHelper::ctor(
                            t_653.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_653.live(), a_652);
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
                        rt::temp!(t_654, Message);
                        rt::temp!(t_656, AssertHelper);
                        Message::ctor(t_654.p());
                        let a_655 = t_654.live() as *const Message;
                        AssertHelper::ctor(
                            t_656.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_656.live(), a_655);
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
                        rt::temp!(t_657, Message);
                        rt::temp!(t_659, AssertHelper);
                        Message::ctor(t_657.p());
                        let a_658 = t_657.live() as *const Message;
                        AssertHelper::ctor(
                            t_659.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_659.live(), a_658);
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
                        rt::temp!(t_660, Message);
                        rt::temp!(t_662, AssertHelper);
                        Message::ctor(t_660.p());
                        let a_661 = t_660.live() as *const Message;
                        AssertHelper::ctor(
                            t_662.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_662.live(), a_661);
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
        // Should only have one entry for each identical constant.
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
            // offset of 6 (because kJumpLoop takes three immediate operands and
            // JumpIfNull takes 1)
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
