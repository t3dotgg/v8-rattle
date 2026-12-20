// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/interpreter/bytecode-array-builder-unittest.cc

use crate::lib::memory::{
    UniquePtrBytecodeArrayBuilderTestAllBytecodesGeneratedTest, UniquePtrBytecodeArrayBuilderTestBackwardJumpsTest,
    UniquePtrBytecodeArrayBuilderTestConstantsTest, UniquePtrBytecodeArrayBuilderTestForwardJumpsTest,
    UniquePtrBytecodeArrayBuilderTestFrameSizesLookGoodTest, UniquePtrBytecodeArrayBuilderTestParametersTest,
    UniquePtrBytecodeArrayBuilderTestRegisterValuesTest, UniquePtrBytecodeArrayBuilderTestSmallSwitchTest,
    UniquePtrBytecodeArrayBuilderTestWideSwitchTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::vector::vector;
use crate::src::ast::ast_value_factory::AstValueFactory;
use crate::src::ast::scopes::{DeclarationScope, Scope};
use crate::src::ast::variables::Variable;
use crate::src::base::flags::{DefineKeyedOwnPropertyFlags, DefineKeyedOwnPropertyInLiteralFlags};
use crate::src::base::logging::{check, check_eq, check_eq_2, cmp_eq_impl_2, cmp_eq_impl_i32_lhs, v8_fatal};
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::codegen::bailout_reason::AbortReason;
use crate::src::codegen::source_position_table::RecordingMode;
use crate::src::common::globals::{
    AddStringConstantAndInternalizeVariant, AllocationType, ContextMode, CreateArgumentsType,
    DefineKeyedOwnPropertyFlag, DefineKeyedOwnPropertyInLiteralFlag, FEEDBACK_IS_EMBEDDED, InitializationFlag,
    IsStaticFlag, LanguageMode, LookupHoistingMode, MaybeAssignedFlag, RELAXED_STORE, REPLMode, SYSTEM_POINTER_SIZE,
    ScopeType, TypeofMode, VariableKind, VariableLocation, VariableMode,
};
use crate::src::copies::base::logging::{cmp_eq_impl_bytecode, cmp_eq_impl_object_smi};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::DirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::interpreter::bytecode_array_builder::{BytecodeArrayBuilder, ToBooleanMode};
use crate::src::interpreter::bytecode_array_iterator::{
    BytecodeArrayIterator, JumpTableTargetOffsets, JumpTableTargetOffsetsIterator,
};
use crate::src::interpreter::bytecode_flags_and_tokens::{CreateClosureFlags, LiteralFlag};
use crate::src::interpreter::bytecode_label::{BytecodeLabel, BytecodeLoopHeader};
use crate::src::interpreter::bytecode_operands::operand_scale;
use crate::src::interpreter::bytecode_register::{Register, RegisterList};
use crate::src::interpreter::bytecode_register_allocator::BytecodeRegisterAllocator;
use crate::src::interpreter::bytecodes::{Bytecode, Bytecodes};
use crate::src::numbers::hash_seed::HashSeed;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::contexts::ContextField;
use crate::src::objects::feedback_vector::FeedbackVectorSpec;
use crate::src::objects::fixed_array_base::TrustedFixedArrayBase;
use crate::src::objects::scope_info::{ScopeInfo, ScopeInfoFlags};
use crate::src::objects::smi::Smi;
use crate::src::parsing::token::TokenValue;
use crate::src::runtime::runtime::FunctionId;
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ge_i32;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_bytecode_array_builder_test;
use crate::test_::unittests::interpreter::bytecode_utils::BytecodeUtils;
use crate::test_::unittests::test_utils::{InternalTestWithIsolate, TestWithIsolateAndZone};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayBuilderTest {
    pub base: TestWithIsolateAndZone,
}

impl BytecodeArrayBuilderTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) = rt::table!(BYTECODE_ARRAY_BUILDER_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayBuilderTestVtable {
    pub destroy: unsafe fn(*mut BytecodeArrayBuilderTest),
    pub delete: unsafe fn(*mut BytecodeArrayBuilderTest),
    pub set_up: unsafe fn(*mut BytecodeArrayBuilderTest),
    pub tear_down: unsafe fn(*mut BytecodeArrayBuilderTest),
    pub test_body: unsafe fn(*mut BytecodeArrayBuilderTest),
    pub setup: unsafe fn(*mut BytecodeArrayBuilderTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_ARRAY_BUILDER_TEST_VTABLE: rt::Const<(rt::VTable<BytecodeArrayBuilderTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BytecodeArrayBuilderTestVtable {
            destroy: BytecodeArrayBuilderTest::destroy,
            delete: |p0| unsafe {
                BytecodeArrayBuilderTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayBuilderTestAllBytecodesGeneratedTest {
    pub base: BytecodeArrayBuilderTest,
}

impl BytecodeArrayBuilderTestAllBytecodesGeneratedTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            script_context_cells = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).script_context_cells, true)
        );
        rt::object!(
            function_context_cells =
                FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).function_context_cells, true)
        );
        rt::local!(
            feedback_spec =
                FeedbackVectorSpec::construct(TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone))
        );
        rt::object!(
            builder = BytecodeArrayBuilder::construct_with_zone(
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                1,
                131,
                feedback_spec,
                RecordingMode::RECORD_SOURCE_POSITIONS
            )
        );
        let factory = Isolate::factory(InternalTestWithIsolate::isolate(this as *const InternalTestWithIsolate));
        rt::object!(
            ast_factory = AstValueFactory::construct(
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                Isolate::ast_string_constants(InternalTestWithIsolate::isolate(this as *const InternalTestWithIsolate)),
                HashSeed::from_isolate(InternalTestWithIsolate::isolate(this as *const InternalTestWithIsolate))
            )
        );
        rt::local!(
            scope = DeclarationScope::construct(
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                ast_factory,
                REPLMode::No
            )
        );
        let scope_info = FactoryBase::<Factory>::new_scope_info::<Isolate>(
            factory as *mut FactoryBase<Factory>,
            0,
            AllocationType::Old,
        );
        let flags = ScopeInfoFlags::new().with_has_context_cells(true);
        ScopeInfo::set_flags(scope_info.arrow().arrow(), flags, RELAXED_STORE);
        ScopeInfo::set_context_local_count(scope_info.arrow().arrow(), 0);
        ScopeInfo::set_parameter_count(scope_info.arrow().arrow(), 0);
        ScopeInfo::set_position_info_start(scope_info.arrow().arrow(), 0);
        ScopeInfo::set_position_info_end(scope_info.arrow().arrow(), 0);
        DeclarationScope::set_script_scope_info(scope, scope_info);
        check_eq!(BytecodeArrayBuilder::locals_count(builder), 131, c"builder.locals_count() == 131");
        check_eq!(BytecodeArrayBuilder::fixed_register_count(builder), 131, c"builder.fixed_register_count() == 131");
        let reg = Register::new(0);
        let other = Register::new(reg.index().wrapping_add(1));
        let wide = Register::new(128);
        let empty = RegisterList::new();
        let single = BytecodeUtils::new_register_list(0, 1);
        let pair = BytecodeUtils::new_register_list(0, 2);
        let triple = BytecodeUtils::new_register_list(0, 3);
        let reg_list = BytecodeUtils::new_register_list(0, 10);
        // Emit argument creation operations.
        BytecodeArrayBuilder::create_arguments(
            BytecodeArrayBuilder::create_arguments(
                BytecodeArrayBuilder::create_arguments(builder, CreateArgumentsType::MappedArguments),
                CreateArgumentsType::UnmappedArguments,
            ),
            CreateArgumentsType::RestParameter,
        );
        // Emit constant loads.
        // Prevent peephole optimization
        // LdaSmi, Star -> LdrSmi.
        BytecodeArrayBuilder::store_accumulator_in_register(
            BytecodeArrayBuilder::load_false(BytecodeArrayBuilder::store_accumulator_in_register(
                BytecodeArrayBuilder::load_true(BytecodeArrayBuilder::store_accumulator_in_register(
                    BytecodeArrayBuilder::load_tdz_hole(BytecodeArrayBuilder::store_accumulator_in_register(
                        BytecodeArrayBuilder::load_the_hole(BytecodeArrayBuilder::store_accumulator_in_register(
                            BytecodeArrayBuilder::load_null(BytecodeArrayBuilder::store_accumulator_in_register(
                                BytecodeArrayBuilder::load_undefined(
                                    BytecodeArrayBuilder::store_accumulator_in_register(
                                        BytecodeArrayBuilder::load_literal_ast_raw_string(
                                            BytecodeArrayBuilder::store_accumulator_in_register(
                                                BytecodeArrayBuilder::load_literal(
                                                    BytecodeArrayBuilder::store_accumulator_in_register(
                                                        BytecodeArrayBuilder::compare_operation(
                                                            BytecodeArrayBuilder::load_literal(
                                                                BytecodeArrayBuilder::store_accumulator_in_register(
                                                                    BytecodeArrayBuilder::load_literal(
                                                                        builder,
                                                                        Smi::zero(),
                                                                    ),
                                                                    reg,
                                                                ),
                                                                Smi::from_int(8),
                                                            ),
                                                            TokenValue::Eq,
                                                            reg,
                                                            FEEDBACK_IS_EMBEDDED,
                                                        ),
                                                        reg,
                                                    ),
                                                    Smi::from_int(10000000),
                                                ),
                                                reg,
                                            ),
                                            AstValueFactory::get_one_byte_string_str(
                                                ast_factory,
                                                c"A constant".as_ptr(),
                                            ),
                                        ),
                                        reg,
                                    ),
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
            wide,
        );
        // Emit Ldar and Star taking care to foil the register optimizer.
        BytecodeArrayBuilder::load_null(BytecodeArrayBuilder::store_accumulator_in_register(
            BytecodeArrayBuilder::binary_operation(
                BytecodeArrayBuilder::load_accumulator_with_register(builder, other),
                TokenValue::Add,
                reg,
                FEEDBACK_IS_EMBEDDED,
            ),
            reg,
        ));
        // The above had a lot of Star0, but we must also emit the rest of
        // the short-star codes.
        for i in 1..16i32 {
            BytecodeArrayBuilder::store_accumulator_in_register(builder, Register::new(i));
        }
        // Emit register-register transfer.
        BytecodeArrayBuilder::move_register(builder, reg, other);
        BytecodeArrayBuilder::move_register(builder, reg, wide);
        let load_global_slot = FeedbackVectorSpec::add_load_global_ic_slot(feedback_spec, TypeofMode::NotInside);
        let load_global_typeof_slot = FeedbackVectorSpec::add_load_global_ic_slot(feedback_spec, TypeofMode::Inside);
        let sloppy_store_global_slot =
            FeedbackVectorSpec::add_store_global_ic_slot(feedback_spec, LanguageMode::Sloppy);
        let load_slot = FeedbackVectorSpec::add_load_ic_slot(feedback_spec);
        let call_slot = FeedbackVectorSpec::add_call_ic_slot(feedback_spec);
        let keyed_load_slot = FeedbackVectorSpec::add_keyed_load_ic_slot(feedback_spec);
        let sloppy_store_slot = FeedbackVectorSpec::add_store_ic_slot(feedback_spec, LanguageMode::Sloppy);
        let strict_store_slot = FeedbackVectorSpec::add_store_ic_slot(feedback_spec, LanguageMode::Strict);
        let sloppy_keyed_store_slot = FeedbackVectorSpec::add_keyed_store_ic_slot(feedback_spec, LanguageMode::Sloppy);
        let strict_keyed_store_slot = FeedbackVectorSpec::add_keyed_store_ic_slot(feedback_spec, LanguageMode::Strict);
        let define_named_own_slot = FeedbackVectorSpec::add_define_named_own_ic_slot(feedback_spec);
        let store_array_element_slot = FeedbackVectorSpec::add_store_in_array_literal_ic_slot(feedback_spec);
        // Emit global load / store operations.
        let name = AstValueFactory::get_one_byte_string_str(ast_factory, c"var_name".as_ptr());
        BytecodeArrayBuilder::store_global(
            BytecodeArrayBuilder::load_global(
                BytecodeArrayBuilder::load_global(builder, name, load_global_slot.to_int(), TypeofMode::NotInside),
                name,
                load_global_typeof_slot.to_int(),
                TypeofMode::Inside,
            ),
            name,
            sloppy_store_global_slot.to_int(),
        );
        // Emit context operations.
        let mut var1 = Variable::new(
            scope as *mut Scope,
            name,
            VariableMode::Let,
            VariableKind::NORMAL_VARIABLE,
            InitializationFlag::CreatedInitialized,
            MaybeAssignedFlag::NotAssigned,
            IsStaticFlag::NotStatic,
        );
        Variable::allocate_to(&raw mut var1, VariableLocation::CONTEXT, 1);
        Variable::set_maybe_assigned_2(&raw mut var1);
        let mut var2 = Variable::new(
            scope as *mut Scope,
            name,
            VariableMode::Let,
            VariableKind::NORMAL_VARIABLE,
            InitializationFlag::CreatedInitialized,
            MaybeAssignedFlag::NotAssigned,
            IsStaticFlag::NotStatic,
        );
        Variable::allocate_to(&raw mut var2, VariableLocation::CONTEXT, 1);
        let mut var3 = Variable::new(
            scope as *mut Scope,
            name,
            VariableMode::Let,
            VariableKind::NORMAL_VARIABLE,
            InitializationFlag::CreatedInitialized,
            MaybeAssignedFlag::NotAssigned,
            IsStaticFlag::NotStatic,
        );
        Variable::allocate_to(&raw mut var3, VariableLocation::CONTEXT, 3);
        // Emit context operations which operate on the script context.
        BytecodeArrayBuilder::store_context_slot(
            BytecodeArrayBuilder::load_context_slot(
                BytecodeArrayBuilder::store_context_slot(
                    BytecodeArrayBuilder::load_context_slot(
                        BytecodeArrayBuilder::pop_context(BytecodeArrayBuilder::push_context(builder, reg), reg),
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
        BytecodeArrayBuilder::load_context_slot(
            BytecodeArrayBuilder::store_context_slot(
                BytecodeArrayBuilder::load_context_slot(
                    BytecodeArrayBuilder::store_context_slot(
                        BytecodeArrayBuilder::load_context_slot(builder, Register::current_context(), &raw mut var1, 0),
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
        rt::local!(
            fun_scope = DeclarationScope::construct_with_scope_type(
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                ScopeType::FUNCTION_SCOPE,
                ast_factory,
                scope_info
            )
        );
        let mut fun_var1 = Variable::new(
            fun_scope as *mut Scope,
            name,
            VariableMode::Var,
            VariableKind::NORMAL_VARIABLE,
            InitializationFlag::CreatedInitialized,
            MaybeAssignedFlag::NotAssigned,
            IsStaticFlag::NotStatic,
        );
        Variable::allocate_to(&raw mut fun_var1, VariableLocation::CONTEXT, 1);
        Variable::set_maybe_assigned_2(&raw mut fun_var1);
        let mut fun_var2 = Variable::new(
            fun_scope as *mut Scope,
            name,
            VariableMode::Var,
            VariableKind::NORMAL_VARIABLE,
            InitializationFlag::CreatedInitialized,
            MaybeAssignedFlag::NotAssigned,
            IsStaticFlag::NotStatic,
        );
        Variable::allocate_to(&raw mut fun_var2, VariableLocation::CONTEXT, 1);
        let mut fun_var3 = Variable::new(
            fun_scope as *mut Scope,
            name,
            VariableMode::Var,
            VariableKind::NORMAL_VARIABLE,
            InitializationFlag::CreatedInitialized,
            MaybeAssignedFlag::NotAssigned,
            IsStaticFlag::NotStatic,
        );
        Variable::allocate_to(&raw mut fun_var3, VariableLocation::CONTEXT, 3);
        BytecodeArrayBuilder::pop_context(
            BytecodeArrayBuilder::store_context_slot(
                BytecodeArrayBuilder::load_context_slot(
                    BytecodeArrayBuilder::store_context_slot(
                        BytecodeArrayBuilder::load_context_slot(
                            BytecodeArrayBuilder::push_context(
                                BytecodeArrayBuilder::store_context_slot(
                                    BytecodeArrayBuilder::load_context_slot(
                                        BytecodeArrayBuilder::store_context_slot(
                                            BytecodeArrayBuilder::load_context_slot(
                                                BytecodeArrayBuilder::store_accumulator_in_register(
                                                    BytecodeArrayBuilder::create_function_context(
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
        let scope_info2 = FactoryBase::<Factory>::new_scope_info::<Isolate>(
            factory as *mut FactoryBase<Factory>,
            0,
            AllocationType::Old,
        );
        let flags2 = ScopeInfoFlags::new().with_has_context_cells(false);
        ScopeInfo::set_flags(scope_info2.arrow().arrow(), flags2, RELAXED_STORE);
        ScopeInfo::set_context_local_count(scope_info2.arrow().arrow(), 0);
        ScopeInfo::set_parameter_count(scope_info2.arrow().arrow(), 0);
        ScopeInfo::set_position_info_start(scope_info2.arrow().arrow(), 0);
        ScopeInfo::set_position_info_end(scope_info2.arrow().arrow(), 0);
        rt::local!(
            fun_scope2 = DeclarationScope::construct_with_scope_type(
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                ScopeType::FUNCTION_SCOPE,
                ast_factory,
                scope_info2
            )
        );
        DeclarationScope::set_has_non_simple_parameters(fun_scope2);
        let mut fun2_var1 = Variable::new(
            fun_scope2 as *mut Scope,
            name,
            VariableMode::Var,
            VariableKind::NORMAL_VARIABLE,
            InitializationFlag::CreatedInitialized,
            MaybeAssignedFlag::NotAssigned,
            IsStaticFlag::NotStatic,
        );
        Variable::allocate_to(&raw mut fun2_var1, VariableLocation::CONTEXT, 1);
        Variable::set_maybe_assigned_2(&raw mut fun2_var1);
        BytecodeArrayBuilder::pop_context(
            BytecodeArrayBuilder::load_context_slot(
                BytecodeArrayBuilder::push_context(
                    BytecodeArrayBuilder::load_context_slot(
                        BytecodeArrayBuilder::store_accumulator_in_register(
                            BytecodeArrayBuilder::create_function_context(builder, fun_scope2 as *const Scope, 1),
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
        let scope_info3 = FactoryBase::<Factory>::new_scope_info::<Isolate>(
            factory as *mut FactoryBase<Factory>,
            0,
            AllocationType::Old,
        );
        let flags3 = ScopeInfoFlags::new().with_is_hoisted_in_context(true);
        ScopeInfo::set_flags(scope_info3.arrow().arrow(), flags3, RELAXED_STORE);
        ScopeInfo::set_context_local_count(scope_info3.arrow().arrow(), 0);
        ScopeInfo::set_parameter_count(scope_info3.arrow().arrow(), 0);
        ScopeInfo::set_position_info_start(scope_info3.arrow().arrow(), 0);
        ScopeInfo::set_position_info_end(scope_info3.arrow().arrow(), 0);
        rt::local!(
            fun_scope3 = DeclarationScope::construct_with_scope_type(
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                ScopeType::FUNCTION_SCOPE,
                ast_factory,
                scope_info3
            )
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Scope::is_hoisted_in_context(
                        fun_scope3 as *const Scope
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc"),
                        228,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"fun_scope3.is_hoisted_in_context()".as_ptr(),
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
        let flags4 = ScopeInfoFlags::new().with_is_hoisted_in_context(false);
        ScopeInfo::set_flags(scope_info3.arrow().arrow(), flags4, RELAXED_STORE);
        rt::local!(
            fun_scope4 = DeclarationScope::construct_with_scope_type(
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                ScopeType::FUNCTION_SCOPE,
                ast_factory,
                scope_info3
            )
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Scope::is_hoisted_in_context(
                        fun_scope4 as *const Scope
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc"),
                        234,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"fun_scope4.is_hoisted_in_context()".as_ptr(),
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
        // Emit load / store property operations.
        BytecodeArrayBuilder::set_private_field(
            BytecodeArrayBuilder::get_private_field(
                BytecodeArrayBuilder::store_in_array_literal(
                    BytecodeArrayBuilder::define_keyed_own_property(
                        BytecodeArrayBuilder::define_named_own_property_in_literal(
                            BytecodeArrayBuilder::define_named_own_property(
                                BytecodeArrayBuilder::set_keyed_property(
                                    BytecodeArrayBuilder::set_named_property_ast_raw_string(
                                        BytecodeArrayBuilder::set_keyed_property(
                                            BytecodeArrayBuilder::set_named_property_ast_raw_string(
                                                BytecodeArrayBuilder::load_enumerated_keyed_property(
                                                    BytecodeArrayBuilder::load_keyed_property(
                                                        BytecodeArrayBuilder::load_named_property_from_super(
                                                            BytecodeArrayBuilder::load_named_property(
                                                                builder,
                                                                reg,
                                                                name,
                                                                load_slot.to_int(),
                                                            ),
                                                            reg,
                                                            name,
                                                            load_slot.to_int(),
                                                        ),
                                                        reg,
                                                        keyed_load_slot.to_int(),
                                                    ),
                                                    reg,
                                                    reg,
                                                    reg,
                                                    keyed_load_slot.to_int(),
                                                ),
                                                reg,
                                                name,
                                                sloppy_store_slot.to_int(),
                                                LanguageMode::Sloppy,
                                            ),
                                            reg,
                                            reg,
                                            sloppy_keyed_store_slot.to_int(),
                                            LanguageMode::Sloppy,
                                        ),
                                        reg,
                                        name,
                                        strict_store_slot.to_int(),
                                        LanguageMode::Strict,
                                    ),
                                    reg,
                                    reg,
                                    strict_keyed_store_slot.to_int(),
                                    LanguageMode::Strict,
                                ),
                                reg,
                                name,
                                define_named_own_slot.to_int(),
                            ),
                            reg,
                            name,
                            define_named_own_slot.to_int(),
                        ),
                        reg,
                        reg,
                        DefineKeyedOwnPropertyFlags::from_flag_define_keyed_own_property_flag(
                            DefineKeyedOwnPropertyFlag::NoFlags,
                        ),
                        define_named_own_slot.to_int(),
                    ),
                    reg,
                    reg,
                    store_array_element_slot.to_int(),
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
        BytecodeArrayBuilder::get_iterator(builder, reg, load_slot.to_int(), call_slot.to_int());
        BytecodeArrayBuilder::for_of_next(builder, reg, reg, 1);
        BytecodeArrayBuilder::array_destructure(builder, pair, 2);
        // Emit load / store lookup slots.
        BytecodeArrayBuilder::store_lookup_slot(
            BytecodeArrayBuilder::store_lookup_slot(
                BytecodeArrayBuilder::store_lookup_slot(
                    BytecodeArrayBuilder::load_lookup_slot(
                        BytecodeArrayBuilder::load_lookup_slot(builder, name, TypeofMode::NotInside),
                        name,
                        TypeofMode::Inside,
                    ),
                    name,
                    LanguageMode::Sloppy,
                    LookupHoistingMode::Normal,
                ),
                name,
                LanguageMode::Sloppy,
                LookupHoistingMode::LegacySloppy,
            ),
            name,
            LanguageMode::Strict,
            LookupHoistingMode::Normal,
        );
        // Emit load / store lookup slots with context fast paths.
        BytecodeArrayBuilder::load_lookup_context_slot(
            BytecodeArrayBuilder::load_lookup_context_slot(
                BytecodeArrayBuilder::load_lookup_context_slot(
                    BytecodeArrayBuilder::load_lookup_context_slot(
                        builder,
                        name,
                        TypeofMode::NotInside,
                        ContextMode::NoContextCells,
                        1,
                        0,
                    ),
                    name,
                    TypeofMode::Inside,
                    ContextMode::NoContextCells,
                    1,
                    0,
                ),
                name,
                TypeofMode::NotInside,
                ContextMode::HasContextCells,
                1,
                0,
            ),
            name,
            TypeofMode::Inside,
            ContextMode::HasContextCells,
            1,
            0,
        );
        // Emit load / store lookup slots with global fast paths.
        BytecodeArrayBuilder::load_lookup_global_slot(
            BytecodeArrayBuilder::load_lookup_global_slot(builder, name, TypeofMode::NotInside, 1, 0),
            name,
            TypeofMode::Inside,
            1,
            0,
        );
        // Emit closure operations.
        BytecodeArrayBuilder::create_closure(builder, 0, 1, CreateClosureFlags::encode(false) as i32);
        // Emit create context operation.
        BytecodeArrayBuilder::create_block_context(builder, scope as *const Scope);
        BytecodeArrayBuilder::create_catch_context(builder, reg, scope as *const Scope);
        BytecodeArrayBuilder::create_function_context(builder, scope as *const Scope, 1);
        BytecodeArrayBuilder::create_eval_context(builder, scope as *const Scope, 1);
        BytecodeArrayBuilder::create_with_context(builder, reg, scope as *const Scope);
        // Emit literal creation operations.
        BytecodeArrayBuilder::create_regexp_literal(
            builder,
            AstValueFactory::get_one_byte_string_str(ast_factory, c"a".as_ptr()),
            0,
            0,
        );
        BytecodeArrayBuilder::create_array_literal(builder, 0, 0, 0);
        BytecodeArrayBuilder::create_object_literal(builder, 0, 0, 0);
        // Emit tagged template operations.
        BytecodeArrayBuilder::get_template_object(builder, 0, 0);
        // Call operations.
        BytecodeArrayBuilder::call_with_spread(
            BytecodeArrayBuilder::call_js_runtime(
                BytecodeArrayBuilder::call_runtime_for_pair(
                    BytecodeArrayBuilder::call_runtime_with_arg(
                        BytecodeArrayBuilder::call_undefined_receiver(
                            BytecodeArrayBuilder::call_undefined_receiver(
                                BytecodeArrayBuilder::call_undefined_receiver(
                                    BytecodeArrayBuilder::call_undefined_receiver(
                                        BytecodeArrayBuilder::call_property(
                                            BytecodeArrayBuilder::call_property(
                                                BytecodeArrayBuilder::call_property(
                                                    BytecodeArrayBuilder::call_property(
                                                        BytecodeArrayBuilder::call_any_receiver(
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
                        FunctionId::IsArray,
                        reg,
                    ),
                    FunctionId::LoadLookupSlotForCall,
                    reg_list,
                    pair,
                ),
                ContextField::PROMISE_THEN_INDEX as i32,
                reg_list,
            ),
            reg,
            reg_list,
            1,
        );
        // Emit binary operator invocations.
        BytecodeArrayBuilder::binary_operation(
            BytecodeArrayBuilder::binary_operation(
                BytecodeArrayBuilder::binary_operation(
                    BytecodeArrayBuilder::binary_operation(
                        BytecodeArrayBuilder::binary_operation(
                            BytecodeArrayBuilder::binary_operation(builder, TokenValue::Add, reg, FEEDBACK_IS_EMBEDDED),
                            TokenValue::Sub,
                            reg,
                            FEEDBACK_IS_EMBEDDED,
                        ),
                        TokenValue::Mul,
                        reg,
                        FEEDBACK_IS_EMBEDDED,
                    ),
                    TokenValue::Div,
                    reg,
                    FEEDBACK_IS_EMBEDDED,
                ),
                TokenValue::Mod,
                reg,
                FEEDBACK_IS_EMBEDDED,
            ),
            TokenValue::Exp,
            reg,
            FEEDBACK_IS_EMBEDDED,
        );
        BytecodeArrayBuilder::add_string_constant_internalize(
            builder,
            TokenValue::Add,
            reg,
            1,
            AddStringConstantAndInternalizeVariant::LhsIsStringConstant,
        );
        // Emit bitwise operator invocations
        BytecodeArrayBuilder::binary_operation(
            BytecodeArrayBuilder::binary_operation(
                BytecodeArrayBuilder::binary_operation(builder, TokenValue::BitOr, reg, FEEDBACK_IS_EMBEDDED),
                TokenValue::BitXor,
                reg,
                FEEDBACK_IS_EMBEDDED,
            ),
            TokenValue::BitAnd,
            reg,
            FEEDBACK_IS_EMBEDDED,
        );
        // Emit shift operator invocations
        BytecodeArrayBuilder::binary_operation(
            BytecodeArrayBuilder::binary_operation(
                BytecodeArrayBuilder::binary_operation(builder, TokenValue::Shl, reg, FEEDBACK_IS_EMBEDDED),
                TokenValue::Sar,
                reg,
                FEEDBACK_IS_EMBEDDED,
            ),
            TokenValue::Shr,
            reg,
            FEEDBACK_IS_EMBEDDED,
        );
        // Emit Smi binary operations.
        BytecodeArrayBuilder::binary_operation_smi_literal(
            BytecodeArrayBuilder::binary_operation_smi_literal(
                BytecodeArrayBuilder::binary_operation_smi_literal(
                    BytecodeArrayBuilder::binary_operation_smi_literal(
                        BytecodeArrayBuilder::binary_operation_smi_literal(
                            BytecodeArrayBuilder::binary_operation_smi_literal(
                                BytecodeArrayBuilder::binary_operation_smi_literal(
                                    BytecodeArrayBuilder::binary_operation_smi_literal(
                                        BytecodeArrayBuilder::binary_operation_smi_literal(
                                            BytecodeArrayBuilder::binary_operation_smi_literal(
                                                BytecodeArrayBuilder::binary_operation_smi_literal(
                                                    BytecodeArrayBuilder::binary_operation_smi_literal(
                                                        builder,
                                                        TokenValue::Add,
                                                        Smi::from_int(42),
                                                        FEEDBACK_IS_EMBEDDED,
                                                    ),
                                                    TokenValue::Sub,
                                                    Smi::from_int(42),
                                                    FEEDBACK_IS_EMBEDDED,
                                                ),
                                                TokenValue::Mul,
                                                Smi::from_int(42),
                                                FEEDBACK_IS_EMBEDDED,
                                            ),
                                            TokenValue::Div,
                                            Smi::from_int(42),
                                            FEEDBACK_IS_EMBEDDED,
                                        ),
                                        TokenValue::Mod,
                                        Smi::from_int(42),
                                        FEEDBACK_IS_EMBEDDED,
                                    ),
                                    TokenValue::Exp,
                                    Smi::from_int(42),
                                    FEEDBACK_IS_EMBEDDED,
                                ),
                                TokenValue::BitOr,
                                Smi::from_int(42),
                                FEEDBACK_IS_EMBEDDED,
                            ),
                            TokenValue::BitXor,
                            Smi::from_int(42),
                            FEEDBACK_IS_EMBEDDED,
                        ),
                        TokenValue::BitAnd,
                        Smi::from_int(42),
                        FEEDBACK_IS_EMBEDDED,
                    ),
                    TokenValue::Shl,
                    Smi::from_int(42),
                    FEEDBACK_IS_EMBEDDED,
                ),
                TokenValue::Sar,
                Smi::from_int(42),
                FEEDBACK_IS_EMBEDDED,
            ),
            TokenValue::Shr,
            Smi::from_int(42),
            FEEDBACK_IS_EMBEDDED,
        );
        // Emit unary and count operator invocations.
        BytecodeArrayBuilder::unary_operation(
            BytecodeArrayBuilder::unary_operation(
                BytecodeArrayBuilder::unary_operation(
                    BytecodeArrayBuilder::unary_operation(
                        BytecodeArrayBuilder::unary_operation(builder, TokenValue::Inc, FEEDBACK_IS_EMBEDDED),
                        TokenValue::Dec,
                        FEEDBACK_IS_EMBEDDED,
                    ),
                    TokenValue::Add,
                    1,
                ),
                TokenValue::Sub,
                FEEDBACK_IS_EMBEDDED,
            ),
            TokenValue::BitNot,
            FEEDBACK_IS_EMBEDDED,
        );
        // Emit unary operator invocations.
        BytecodeArrayBuilder::type_of(
            BytecodeArrayBuilder::logical_not(
                BytecodeArrayBuilder::logical_not(builder, ToBooleanMode::ConvertToBoolean),
                ToBooleanMode::AlreadyBoolean,
            ),
            1,
        );
        // Emit delete
        BytecodeArrayBuilder::delete(
            BytecodeArrayBuilder::delete(builder, reg, LanguageMode::Sloppy),
            reg,
            LanguageMode::Strict,
        );
        // Emit construct.
        BytecodeArrayBuilder::construct_forward_all_args(
            BytecodeArrayBuilder::construct_with_spread(
                BytecodeArrayBuilder::construct(builder, reg, reg_list, 1),
                reg,
                reg_list,
                1,
            ),
            reg,
            1,
        );
        // Emit test operator invocations.
        BytecodeArrayBuilder::compare_null(BytecodeArrayBuilder::compare_undefined(
            BytecodeArrayBuilder::compare_undetectable(BytecodeArrayBuilder::compare_reference(
                BytecodeArrayBuilder::compare_operation(
                    BytecodeArrayBuilder::compare_operation(
                        BytecodeArrayBuilder::compare_type_of(
                            BytecodeArrayBuilder::compare_operation(
                                BytecodeArrayBuilder::compare_operation(
                                    BytecodeArrayBuilder::compare_operation(
                                        BytecodeArrayBuilder::compare_operation(
                                            BytecodeArrayBuilder::compare_operation(
                                                BytecodeArrayBuilder::compare_operation(
                                                    builder,
                                                    TokenValue::Eq,
                                                    reg,
                                                    FEEDBACK_IS_EMBEDDED,
                                                ),
                                                TokenValue::EqStrict,
                                                reg,
                                                FEEDBACK_IS_EMBEDDED,
                                            ),
                                            TokenValue::LessThan,
                                            reg,
                                            FEEDBACK_IS_EMBEDDED,
                                        ),
                                        TokenValue::GreaterThan,
                                        reg,
                                        FEEDBACK_IS_EMBEDDED,
                                    ),
                                    TokenValue::LessThanEq,
                                    reg,
                                    FEEDBACK_IS_EMBEDDED,
                                ),
                                TokenValue::GreaterThanEq,
                                reg,
                                FEEDBACK_IS_EMBEDDED,
                            ),
                            LiteralFlag::Number,
                        ),
                        TokenValue::InstanceOf,
                        reg,
                        2,
                    ),
                    TokenValue::In,
                    reg,
                    3,
                ),
                reg,
            )),
        ));
        // Emit conversion operator invocations.
        BytecodeArrayBuilder::to_boolean(
            BytecodeArrayBuilder::to_string(BytecodeArrayBuilder::to_name(BytecodeArrayBuilder::to_object(
                BytecodeArrayBuilder::to_numeric(BytecodeArrayBuilder::to_number(builder, 1), 1),
                reg,
            ))),
            ToBooleanMode::ConvertToBoolean,
        );
        // Emit get_super_constructor.
        BytecodeArrayBuilder::get_super_constructor(builder, reg);
        // Constructor check for get_super_constructor.
        BytecodeArrayBuilder::throw_if_not_super_constructor(builder, reg);
        // Hole checks.
        BytecodeArrayBuilder::throw_super_not_called_if_tdz_hole(
            BytecodeArrayBuilder::throw_super_already_called_if_not_tdz_hole(
                BytecodeArrayBuilder::throw_reference_error_if_tdz_hole(builder, name),
            ),
        );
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
        BytecodeArrayBuilder::bind(BytecodeArrayBuilder::jump_loop(BytecodeArrayBuilder::bind(BytecodeArrayBuilder::jump_if_false(BytecodeArrayBuilder::bind(BytecodeArrayBuilder::jump_if_false(BytecodeArrayBuilder::bind(BytecodeArrayBuilder::jump_if_true(BytecodeArrayBuilder::bind(BytecodeArrayBuilder::jump_if_true(BytecodeArrayBuilder::bind(BytecodeArrayBuilder::jump_if_for_in_done(BytecodeArrayBuilder::bind(BytecodeArrayBuilder::jump_if_js_receiver(BytecodeArrayBuilder::bind(BytecodeArrayBuilder::jump_if_undefined_or_null(BytecodeArrayBuilder::bind(BytecodeArrayBuilder::jump_if_not_undefined(BytecodeArrayBuilder::bind(BytecodeArrayBuilder::jump_if_undefined(BytecodeArrayBuilder::bind(BytecodeArrayBuilder::jump_if_not_null(BytecodeArrayBuilder::bind(BytecodeArrayBuilder::jump_if_null(BytecodeArrayBuilder::bind(BytecodeArrayBuilder::jump(BytecodeArrayBuilder::bind_bytecode_loop_header(BytecodeArrayBuilder::jump_if_null(builder, &raw mut after_loop), &raw mut loop_header), &raw mut after_jump1), &raw mut after_jump1), &raw mut after_jump2), &raw mut after_jump2), &raw mut after_jump3), &raw mut after_jump3), &raw mut after_jump4), &raw mut after_jump4), &raw mut after_jump5), &raw mut after_jump5), &raw mut after_jump6), &raw mut after_jump6), &raw mut after_jump7), &raw mut after_jump7), &raw mut after_jump8, reg, reg), &raw mut after_jump8), ToBooleanMode::ConvertToBoolean, &raw mut after_jump9), &raw mut after_jump9), ToBooleanMode::AlreadyBoolean, &raw mut after_jump10), &raw mut after_jump10), ToBooleanMode::ConvertToBoolean, &raw mut after_jump11), &raw mut after_jump11), ToBooleanMode::AlreadyBoolean, &raw mut after_jump12), &raw mut after_jump12), &raw mut loop_header, 0, 0, 0), &raw mut after_loop);
        rt::local!(end, [BytecodeLabel; 12]);
        rt::construct_array(end as *mut BytecodeLabel, rt::len(end), |e_9| *e_9 = BytecodeLabel::new());
        // Longer jumps with constant operands
        let mut after_jump = BytecodeLabel::new();
        BytecodeArrayBuilder::jump_if_for_in_done(
            BytecodeArrayBuilder::jump_if_js_receiver(
                BytecodeArrayBuilder::load_literal_ast_raw_string(
                    BytecodeArrayBuilder::jump_if_undefined_or_null(
                        BytecodeArrayBuilder::jump_if_not_undefined(
                            BytecodeArrayBuilder::jump_if_undefined(
                                BytecodeArrayBuilder::jump_if_not_null(
                                    BytecodeArrayBuilder::jump_if_null(
                                        BytecodeArrayBuilder::jump_if_false(
                                            BytecodeArrayBuilder::jump_if_false(
                                                BytecodeArrayBuilder::jump_if_true(
                                                    BytecodeArrayBuilder::jump_if_true(
                                                        BytecodeArrayBuilder::bind(
                                                            BytecodeArrayBuilder::jump(
                                                                BytecodeArrayBuilder::jump_if_null(
                                                                    builder,
                                                                    &raw mut after_jump,
                                                                ),
                                                                &raw mut (*end)[0],
                                                            ),
                                                            &raw mut after_jump,
                                                        ),
                                                        ToBooleanMode::ConvertToBoolean,
                                                        &raw mut (*end)[1],
                                                    ),
                                                    ToBooleanMode::AlreadyBoolean,
                                                    &raw mut (*end)[2],
                                                ),
                                                ToBooleanMode::ConvertToBoolean,
                                                &raw mut (*end)[3],
                                            ),
                                            ToBooleanMode::AlreadyBoolean,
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
        let jump_table = BytecodeArrayBuilder::allocate_jump_table(builder, 1, 0);
        BytecodeArrayBuilder::bind_bytecode_jump_table(
            BytecodeArrayBuilder::switch_on_smi_no_feedback(builder, jump_table),
            jump_table,
            0,
        );
        // Emit set pending message bytecode.
        BytecodeArrayBuilder::set_pending_message(builder);
        // Emit throw and re-throw in it's own basic block so that the rest of the
        // code isn't omitted due to being dead.
        let mut after_throw = BytecodeLabel::new();
        let mut after_rethrow = BytecodeLabel::new();
        BytecodeArrayBuilder::bind(
            BytecodeArrayBuilder::throw(BytecodeArrayBuilder::jump_if_null(builder, &raw mut after_throw)),
            &raw mut after_throw,
        );
        BytecodeArrayBuilder::bind(
            BytecodeArrayBuilder::re_throw(BytecodeArrayBuilder::jump_if_null(builder, &raw mut after_rethrow)),
            &raw mut after_rethrow,
        );
        BytecodeArrayBuilder::for_in_step(
            BytecodeArrayBuilder::for_in_next(
                BytecodeArrayBuilder::for_in_prepare(BytecodeArrayBuilder::for_in_enumerate(builder, reg), triple, 1),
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
            BytecodeArrayBuilder::load_literal_f64(builder, 2.5321 + i as f64);
        }
        BytecodeArrayBuilder::load_literal(builder, Smi::from_int(20000000));
        let wide_name = AstValueFactory::get_one_byte_string_str(ast_factory, c"var_wide_name".as_ptr());
        BytecodeArrayBuilder::define_keyed_own_property_in_literal(
            builder,
            reg,
            reg,
            DefineKeyedOwnPropertyInLiteralFlags::from_flag_define_keyed_own_property_in_literal_flag(
                DefineKeyedOwnPropertyInLiteralFlag::NoFlags,
            ),
            0,
        );
        // Emit wide context operations.
        let mut var = Variable::new(
            scope as *mut Scope,
            name,
            VariableMode::Var,
            VariableKind::NORMAL_VARIABLE,
            InitializationFlag::CreatedInitialized,
            MaybeAssignedFlag::NotAssigned,
            IsStaticFlag::NotStatic,
        );
        Variable::allocate_to(&raw mut var, VariableLocation::CONTEXT, 1024);
        Variable::set_maybe_assigned_2(&raw mut var);
        BytecodeArrayBuilder::store_context_slot(
            BytecodeArrayBuilder::load_context_slot(builder, reg, &raw mut var, 0),
            reg,
            &raw mut var,
            0,
        );
        // Emit wide load / store lookup slots.
        BytecodeArrayBuilder::store_lookup_slot(
            BytecodeArrayBuilder::store_lookup_slot(
                BytecodeArrayBuilder::store_lookup_slot(
                    BytecodeArrayBuilder::load_lookup_slot(
                        BytecodeArrayBuilder::load_lookup_slot(builder, wide_name, TypeofMode::NotInside),
                        wide_name,
                        TypeofMode::Inside,
                    ),
                    wide_name,
                    LanguageMode::Sloppy,
                    LookupHoistingMode::Normal,
                ),
                wide_name,
                LanguageMode::Sloppy,
                LookupHoistingMode::LegacySloppy,
            ),
            wide_name,
            LanguageMode::Strict,
            LookupHoistingMode::Normal,
        );
        // CreateClosureWide
        BytecodeArrayBuilder::create_closure(builder, 1000, 321, CreateClosureFlags::encode(false) as i32);
        // Emit wide variant of literal creation operations.
        BytecodeArrayBuilder::clone_object(
            BytecodeArrayBuilder::create_empty_object_literal(BytecodeArrayBuilder::create_object_literal(
                BytecodeArrayBuilder::create_array_from_iterable(BytecodeArrayBuilder::create_empty_array_literal(
                    BytecodeArrayBuilder::create_array_literal(
                        BytecodeArrayBuilder::create_regexp_literal(
                            builder,
                            AstValueFactory::get_one_byte_string_str(ast_factory, c"wide_literal".as_ptr()),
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
        BytecodeArrayBuilder::store_module_variable(
            BytecodeArrayBuilder::store_module_variable(
                BytecodeArrayBuilder::store_module_variable(
                    BytecodeArrayBuilder::load_module_variable(
                        BytecodeArrayBuilder::load_module_variable(
                            BytecodeArrayBuilder::load_module_variable(builder, -1, 42),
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
        BytecodeArrayBuilder::resume_generator(
            BytecodeArrayBuilder::bind(
                BytecodeArrayBuilder::suspend_generator(
                    BytecodeArrayBuilder::jump_if_true(builder, ToBooleanMode::AlreadyBoolean, &raw mut after_suspend),
                    reg,
                    reg_list,
                    0,
                ),
                &raw mut after_suspend,
            ),
            reg,
            reg_list,
        );
        let gen_jump_table = BytecodeArrayBuilder::allocate_jump_table(builder, 1, 0);
        BytecodeArrayBuilder::bind_bytecode_jump_table(
            BytecodeArrayBuilder::switch_on_generator_state(builder, reg, gen_jump_table),
            gen_jump_table,
            0,
        );
        // Intrinsics handled by the interpreter.
        BytecodeArrayBuilder::call_runtime_with_args(builder, FunctionId::InlineAsyncFunctionReject, reg_list);
        // Emit debugger bytecode.
        BytecodeArrayBuilder::debugger(builder);
        // Emit set_prototype_properties bytecode.
        BytecodeArrayBuilder::set_prototype_properties(builder, 0, 0);
        // Emit abort bytecode.
        let mut after_abort = BytecodeLabel::new();
        BytecodeArrayBuilder::bind(
            BytecodeArrayBuilder::abort(
                BytecodeArrayBuilder::jump_if_null(builder, &raw mut after_abort),
                AbortReason::OperandIsASmi,
            ),
            &raw mut after_abort,
        );
        // Insert dummy ops to force longer jumps.
        for _ in 0..256i32 {
            BytecodeArrayBuilder::debugger(builder);
        }
        // Emit block counter increments.
        BytecodeArrayBuilder::inc_block_counter(builder, 0);
        // Bind labels for long jumps at the very end.
        let mut i: usize = 0;
        while i < rt::len(end) {
            BytecodeArrayBuilder::bind(builder, (end as *mut BytecodeLabel).add(i));
            i += 1;
        }
        // Return must be the last instruction.
        BytecodeArrayBuilder::return_(builder);
        // Generate BytecodeArray.
        AstValueFactory::internalize::<Isolate, Factory>(
            ast_factory,
            InternalTestWithIsolate::isolate(this as *const InternalTestWithIsolate),
        );
        let the_array =
            DirectHandle::<BytecodeArray>::from_handle(BytecodeArrayBuilder::to_bytecode_array::<Isolate, Factory>(
                builder,
                InternalTestWithIsolate::isolate(this as *const InternalTestWithIsolate),
            ));
        check_eq!(
            BytecodeArray::frame_size(the_array.arrow().arrow().arrow()),
            BytecodeArrayBuilder::total_register_count(builder).wrapping_mul(SYSTEM_POINTER_SIZE),
            c"the_array->frame_size() == builder.total_register_count() * kSystemPointerSize"
        );
        // Build scorecard of bytecodes encountered in the BytecodeArray.
        rt::scoped!(vector<i32, allocator<i32>>, scorecard = vector::<i32, allocator<i32>>::with_n((Bytecodes::to_byte(Bytecode::LAST) as i32 + 1) as usize));
        let mut final_bytecode = Bytecode::LdaZero;
        let mut i: i32 = 0;
        while i < BytecodeArray::length(the_array.arrow().arrow().arrow()) {
            let mut code = BytecodeArray::get(the_array.arrow().arrow().arrow(), i);
            let p = vector::<i32, allocator<i32>>::index_mut(&raw mut scorecard, code as usize);
            *p = (*p).wrapping_add(1);
            final_bytecode = Bytecodes::from_byte(code);
            let mut operand_scale = operand_scale::SINGLE;
            let mut prefix_offset: i32 = 0;
            if Bytecodes::is_prefix_scaling_bytecode(final_bytecode) {
                operand_scale = Bytecodes::prefix_bytecode_to_operand_scale(final_bytecode);
                prefix_offset = 1;
                code = BytecodeArray::get(the_array.arrow().arrow().arrow(), i + 1);
                let p_2 = vector::<i32, allocator<i32>>::index_mut(&raw mut scorecard, code as usize);
                *p_2 = (*p_2).wrapping_add(1);
                final_bytecode = Bytecodes::from_byte(code);
            }
            i = i.wrapping_add(prefix_offset.wrapping_add(Bytecodes::size(final_bytecode, operand_scale)));
        }
        // Insert entry for illegal bytecode as this is never willingly emitted.
        *vector::<i32, allocator<i32>>::index_mut(&raw mut scorecard, Bytecodes::to_byte(Bytecode::Illegal) as usize) =
            1;
        // This bytecode is too inconvenient to test manually.
        *vector::<i32, allocator<i32>>::index_mut(
            &raw mut scorecard,
            Bytecodes::to_byte(Bytecode::FindNonDefaultConstructorOrConstruct) as usize,
        ) = 1;
        // Check return occurs at the end and only once in the BytecodeArray.
        let _cmp = cmp_eq_impl_bytecode(final_bytecode, Bytecode::Return);
        rt::check!(_cmp, v8_fatal, c"final_bytecode == Bytecode::kReturn");
        check_eq!(
            *vector::<i32, allocator<i32>>::index_mut(&raw mut scorecard, Bytecodes::to_byte(final_bytecode) as usize),
            1,
            c"scorecard[Bytecodes::ToByte(final_bytecode)] == 1"
        );
        if !Bytecodes::is_debug_break(Bytecode::Wide) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kWide)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::Wide) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::ExtraWide) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kExtraWide)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::ExtraWide) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::DebugBreakWide) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kDebugBreakWide)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::DebugBreakWide) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::DebugBreakExtraWide) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kDebugBreakExtraWide)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::DebugBreakExtraWide) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::DebugBreak0) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kDebugBreak0)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::DebugBreak0) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::DebugBreak1) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kDebugBreak1)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::DebugBreak1) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::DebugBreak2) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kDebugBreak2)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::DebugBreak2) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::DebugBreak3) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kDebugBreak3)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::DebugBreak3) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::DebugBreak4) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kDebugBreak4)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::DebugBreak4) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::DebugBreak5) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kDebugBreak5)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::DebugBreak5) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::DebugBreak6) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kDebugBreak6)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::DebugBreak6) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::Ldar) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kLdar)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::Ldar) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::LdaZero) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kLdaZero)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::LdaZero) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::LdaSmi) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kLdaSmi)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::LdaSmi) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::LdaUndefined) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kLdaUndefined)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::LdaUndefined) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::LdaNull) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kLdaNull)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::LdaNull) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::LdaTheHole) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kLdaTheHole)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::LdaTheHole) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::LdaTdzHole) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kLdaTdzHole)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::LdaTdzHole) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::LdaTrue) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kLdaTrue)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::LdaTrue) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::LdaFalse) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kLdaFalse)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::LdaFalse) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::LdaConstant) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kLdaConstant)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::LdaConstant) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::LdaContextSlotNoCell) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kLdaContextSlotNoCell)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::LdaContextSlotNoCell) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::LdaContextSlot) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kLdaContextSlot)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::LdaContextSlot) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::LdaImmutableContextSlot) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kLdaImmutableContextSlot)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::LdaImmutableContextSlot) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::LdaCurrentContextSlotNoCell) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kLdaCurrentContextSlotNoCell)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::LdaCurrentContextSlotNoCell) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::LdaCurrentContextSlot) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kLdaCurrentContextSlot)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::LdaCurrentContextSlot) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::LdaImmutableCurrentContextSlot) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kLdaImmutableCurrentContextSlot)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::LdaImmutableCurrentContextSlot) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::Star) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kStar)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::Star) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::Mov) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kMov)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::Mov) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::PushContext) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kPushContext)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::PushContext) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::PopContext) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kPopContext)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::PopContext) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::TestReferenceEqual) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kTestReferenceEqual)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::TestReferenceEqual) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::TestUndetectable) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kTestUndetectable)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::TestUndetectable) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::TestNull) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kTestNull)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::TestNull) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::TestUndefined) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kTestUndefined)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::TestUndefined) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::TestTypeOf) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kTestTypeOf)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::TestTypeOf) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::LdaGlobal) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kLdaGlobal)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::LdaGlobal) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::LdaGlobalInsideTypeof) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kLdaGlobalInsideTypeof)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::LdaGlobalInsideTypeof) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::StaGlobal) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kStaGlobal)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::StaGlobal) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::StaContextSlotNoCell) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kStaContextSlotNoCell)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::StaContextSlotNoCell) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::StaCurrentContextSlotNoCell) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kStaCurrentContextSlotNoCell)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::StaCurrentContextSlotNoCell) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::StaContextSlot) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kStaContextSlot)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::StaContextSlot) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::StaCurrentContextSlot) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kStaCurrentContextSlot)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::StaCurrentContextSlot) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::LdaLookupSlot) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kLdaLookupSlot)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::LdaLookupSlot) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::LdaLookupContextSlotNoCell) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kLdaLookupContextSlotNoCell)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::LdaLookupContextSlotNoCell) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::LdaLookupContextSlot) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kLdaLookupContextSlot)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::LdaLookupContextSlot) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::LdaLookupGlobalSlot) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kLdaLookupGlobalSlot)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::LdaLookupGlobalSlot) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::LdaLookupSlotInsideTypeof) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kLdaLookupSlotInsideTypeof)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::LdaLookupSlotInsideTypeof) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::LdaLookupContextSlotNoCellInsideTypeof) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kLdaLookupContextSlotNoCellInsideTypeof)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::LdaLookupContextSlotNoCellInsideTypeof) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::LdaLookupContextSlotInsideTypeof) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kLdaLookupContextSlotInsideTypeof)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::LdaLookupContextSlotInsideTypeof) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::LdaLookupGlobalSlotInsideTypeof) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kLdaLookupGlobalSlotInsideTypeof)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::LdaLookupGlobalSlotInsideTypeof) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::StaLookupSlot) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kStaLookupSlot)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::StaLookupSlot) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::GetNamedProperty) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kGetNamedProperty)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::GetNamedProperty) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::GetNamedPropertyFromSuper) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kGetNamedPropertyFromSuper)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::GetNamedPropertyFromSuper) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::GetKeyedProperty) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kGetKeyedProperty)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::GetKeyedProperty) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::GetEnumeratedKeyedProperty) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kGetEnumeratedKeyedProperty)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::GetEnumeratedKeyedProperty) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::GetPrivateField) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kGetPrivateField)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::GetPrivateField) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::LdaModuleVariable) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kLdaModuleVariable)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::LdaModuleVariable) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::StaModuleVariable) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kStaModuleVariable)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::StaModuleVariable) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::SetNamedProperty) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kSetNamedProperty)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::SetNamedProperty) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::DefineNamedOwnProperty) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kDefineNamedOwnProperty)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::DefineNamedOwnProperty) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::DefineNamedOwnPropertyInLiteral) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kDefineNamedOwnPropertyInLiteral)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::DefineNamedOwnPropertyInLiteral) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::SetKeyedProperty) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kSetKeyedProperty)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::SetKeyedProperty) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::DefineKeyedOwnProperty) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kDefineKeyedOwnProperty)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::DefineKeyedOwnProperty) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::StaInArrayLiteral) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kStaInArrayLiteral)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::StaInArrayLiteral) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::DefineKeyedOwnPropertyInLiteral) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kDefineKeyedOwnPropertyInLiteral)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::DefineKeyedOwnPropertyInLiteral) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::SetPrototypeProperties) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kSetPrototypeProperties)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::SetPrototypeProperties) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::SetPrivateField) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kSetPrivateField)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::SetPrivateField) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::Add) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kAdd)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::Add) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::Sub) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kSub)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::Sub) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::Mul) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kMul)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::Mul) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::Div) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kDiv)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::Div) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::Mod) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kMod)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::Mod) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::Exp) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kExp)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::Exp) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::BitwiseOr) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kBitwiseOr)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::BitwiseOr) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::BitwiseXor) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kBitwiseXor)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::BitwiseXor) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::BitwiseAnd) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kBitwiseAnd)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::BitwiseAnd) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::ShiftLeft) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kShiftLeft)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::ShiftLeft) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::ShiftRight) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kShiftRight)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::ShiftRight) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::ShiftRightLogical) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kShiftRightLogical)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::ShiftRightLogical) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::Add_StringConstant_Internalize) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kAdd_StringConstant_Internalize)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::Add_StringConstant_Internalize) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::AddSmi) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kAddSmi)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::AddSmi) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::SubSmi) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kSubSmi)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::SubSmi) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::MulSmi) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kMulSmi)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::MulSmi) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::DivSmi) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kDivSmi)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::DivSmi) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::ModSmi) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kModSmi)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::ModSmi) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::ExpSmi) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kExpSmi)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::ExpSmi) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::BitwiseOrSmi) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kBitwiseOrSmi)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::BitwiseOrSmi) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::BitwiseXorSmi) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kBitwiseXorSmi)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::BitwiseXorSmi) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::BitwiseAndSmi) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kBitwiseAndSmi)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::BitwiseAndSmi) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::ShiftLeftSmi) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kShiftLeftSmi)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::ShiftLeftSmi) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::ShiftRightSmi) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kShiftRightSmi)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::ShiftRightSmi) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::ShiftRightLogicalSmi) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kShiftRightLogicalSmi)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::ShiftRightLogicalSmi) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::Inc) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kInc)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::Inc) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::Dec) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kDec)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::Dec) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::Negate) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kNegate)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::Negate) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::BitwiseNot) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kBitwiseNot)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::BitwiseNot) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::ToBooleanLogicalNot) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kToBooleanLogicalNot)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::ToBooleanLogicalNot) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::LogicalNot) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kLogicalNot)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::LogicalNot) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::TypeOf) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kTypeOf)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::TypeOf) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::DeletePropertyStrict) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kDeletePropertyStrict)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::DeletePropertyStrict) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::DeletePropertySloppy) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kDeletePropertySloppy)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::DeletePropertySloppy) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::GetSuperConstructor) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kGetSuperConstructor)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::GetSuperConstructor) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::FindNonDefaultConstructorOrConstruct) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kFindNonDefaultConstructorOrConstruct)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::FindNonDefaultConstructorOrConstruct) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::CallAnyReceiver) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kCallAnyReceiver)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::CallAnyReceiver) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::CallProperty) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kCallProperty)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::CallProperty) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::CallProperty0) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kCallProperty0)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::CallProperty0) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::CallProperty1) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kCallProperty1)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::CallProperty1) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::CallProperty2) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kCallProperty2)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::CallProperty2) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::CallUndefinedReceiver) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kCallUndefinedReceiver)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::CallUndefinedReceiver) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::CallUndefinedReceiver0) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kCallUndefinedReceiver0)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::CallUndefinedReceiver0) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::CallUndefinedReceiver1) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kCallUndefinedReceiver1)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::CallUndefinedReceiver1) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::CallUndefinedReceiver2) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kCallUndefinedReceiver2)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::CallUndefinedReceiver2) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::CallWithSpread) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kCallWithSpread)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::CallWithSpread) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::CallRuntime) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kCallRuntime)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::CallRuntime) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::CallRuntimeForPair) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kCallRuntimeForPair)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::CallRuntimeForPair) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::CallJSRuntime) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kCallJSRuntime)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::CallJSRuntime) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::InvokeIntrinsic) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kInvokeIntrinsic)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::InvokeIntrinsic) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::Construct) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kConstruct)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::Construct) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::ConstructWithSpread) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kConstructWithSpread)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::ConstructWithSpread) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::ConstructForwardAllArgs) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kConstructForwardAllArgs)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::ConstructForwardAllArgs) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::TestEqual) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kTestEqual)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::TestEqual) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::TestEqualStrict) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kTestEqualStrict)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::TestEqualStrict) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::TestLessThan) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kTestLessThan)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::TestLessThan) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::TestGreaterThan) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kTestGreaterThan)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::TestGreaterThan) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::TestLessThanOrEqual) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kTestLessThanOrEqual)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::TestLessThanOrEqual) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::TestGreaterThanOrEqual) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kTestGreaterThanOrEqual)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::TestGreaterThanOrEqual) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::TestInstanceOf) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kTestInstanceOf)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::TestInstanceOf) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::TestIn) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kTestIn)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::TestIn) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::ToName) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kToName)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::ToName) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::ToNumber) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kToNumber)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::ToNumber) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::ToNumeric) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kToNumeric)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::ToNumeric) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::ToObject) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kToObject)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::ToObject) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::ToString) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kToString)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::ToString) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::ToBoolean) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kToBoolean)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::ToBoolean) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::CreateRegExpLiteral) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kCreateRegExpLiteral)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::CreateRegExpLiteral) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::CreateArrayLiteral) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kCreateArrayLiteral)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::CreateArrayLiteral) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::CreateArrayFromIterable) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kCreateArrayFromIterable)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::CreateArrayFromIterable) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::CreateEmptyArrayLiteral) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kCreateEmptyArrayLiteral)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::CreateEmptyArrayLiteral) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::CreateObjectLiteral) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kCreateObjectLiteral)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::CreateObjectLiteral) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::CreateEmptyObjectLiteral) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kCreateEmptyObjectLiteral)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::CreateEmptyObjectLiteral) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::CloneObject) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kCloneObject)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::CloneObject) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::GetTemplateObject) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kGetTemplateObject)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::GetTemplateObject) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::CreateClosure) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kCreateClosure)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::CreateClosure) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::CreateBlockContext) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kCreateBlockContext)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::CreateBlockContext) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::CreateCatchContext) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kCreateCatchContext)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::CreateCatchContext) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::CreateFunctionContext) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kCreateFunctionContext)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::CreateFunctionContext) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::CreateFunctionContextWithCells) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kCreateFunctionContextWithCells)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::CreateFunctionContextWithCells) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::CreateEvalContext) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kCreateEvalContext)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::CreateEvalContext) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::CreateWithContext) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kCreateWithContext)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::CreateWithContext) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::CreateMappedArguments) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kCreateMappedArguments)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::CreateMappedArguments) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::CreateUnmappedArguments) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kCreateUnmappedArguments)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::CreateUnmappedArguments) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::CreateRestParameter) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kCreateRestParameter)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::CreateRestParameter) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::JumpLoop) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kJumpLoop)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::JumpLoop) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::Jump) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kJump)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::Jump) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::JumpConstant) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kJumpConstant)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::JumpConstant) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::JumpIfNullConstant) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kJumpIfNullConstant)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::JumpIfNullConstant) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::JumpIfNotNullConstant) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kJumpIfNotNullConstant)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::JumpIfNotNullConstant) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::JumpIfUndefinedConstant) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kJumpIfUndefinedConstant)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::JumpIfUndefinedConstant) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::JumpIfNotUndefinedConstant) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kJumpIfNotUndefinedConstant)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::JumpIfNotUndefinedConstant) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::JumpIfUndefinedOrNullConstant) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kJumpIfUndefinedOrNullConstant)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::JumpIfUndefinedOrNullConstant) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::JumpIfTrueConstant) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kJumpIfTrueConstant)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::JumpIfTrueConstant) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::JumpIfFalseConstant) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kJumpIfFalseConstant)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::JumpIfFalseConstant) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::JumpIfJSReceiverConstant) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kJumpIfJSReceiverConstant)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::JumpIfJSReceiverConstant) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::JumpIfForInDoneConstant) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kJumpIfForInDoneConstant)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::JumpIfForInDoneConstant) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::JumpIfToBooleanTrueConstant) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kJumpIfToBooleanTrueConstant)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::JumpIfToBooleanTrueConstant) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::JumpIfToBooleanFalseConstant) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kJumpIfToBooleanFalseConstant)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::JumpIfToBooleanFalseConstant) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::JumpIfToBooleanTrue) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kJumpIfToBooleanTrue)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::JumpIfToBooleanTrue) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::JumpIfToBooleanFalse) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kJumpIfToBooleanFalse)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::JumpIfToBooleanFalse) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::JumpIfTrue) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kJumpIfTrue)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::JumpIfTrue) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::JumpIfFalse) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kJumpIfFalse)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::JumpIfFalse) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::JumpIfNull) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kJumpIfNull)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::JumpIfNull) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::JumpIfNotNull) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kJumpIfNotNull)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::JumpIfNotNull) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::JumpIfUndefined) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kJumpIfUndefined)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::JumpIfUndefined) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::JumpIfNotUndefined) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kJumpIfNotUndefined)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::JumpIfNotUndefined) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::JumpIfUndefinedOrNull) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kJumpIfUndefinedOrNull)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::JumpIfUndefinedOrNull) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::JumpIfJSReceiver) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kJumpIfJSReceiver)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::JumpIfJSReceiver) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::JumpIfForInDone) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kJumpIfForInDone)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::JumpIfForInDone) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::SwitchOnSmiNoFeedback) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kSwitchOnSmiNoFeedback)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::SwitchOnSmiNoFeedback) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::ForInEnumerate) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kForInEnumerate)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::ForInEnumerate) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::ForInPrepare) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kForInPrepare)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::ForInPrepare) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::ForInNext) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kForInNext)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::ForInNext) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::ForInStep) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kForInStep)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::ForInStep) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::ForOfNext) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kForOfNext)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::ForOfNext) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::SetPendingMessage) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kSetPendingMessage)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::SetPendingMessage) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::Throw) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kThrow)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::Throw) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::ReThrow) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kReThrow)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::ReThrow) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::Return) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kReturn)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::Return) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::ThrowReferenceErrorIfTdzHole) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kThrowReferenceErrorIfTdzHole)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::ThrowReferenceErrorIfTdzHole) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::ThrowSuperNotCalledIfTdzHole) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kThrowSuperNotCalledIfTdzHole)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::ThrowSuperNotCalledIfTdzHole) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::ThrowSuperAlreadyCalledIfNotTdzHole) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kThrowSuperAlreadyCalledIfNotTdzHole)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::ThrowSuperAlreadyCalledIfNotTdzHole) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::ThrowIfNotSuperConstructor) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kThrowIfNotSuperConstructor)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::ThrowIfNotSuperConstructor) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::SwitchOnGeneratorState) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kSwitchOnGeneratorState)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::SwitchOnGeneratorState) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::SuspendGenerator) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kSuspendGenerator)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::SuspendGenerator) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::ResumeGenerator) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kResumeGenerator)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::ResumeGenerator) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::GetIterator) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kGetIterator)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::GetIterator) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::ArrayDestructure) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kArrayDestructure)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::ArrayDestructure) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::Debugger) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kDebugger)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::Debugger) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::IncBlockCounter) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kIncBlockCounter)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::IncBlockCounter) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::Abort) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kAbort)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::Abort) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::Star15) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kStar15)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::Star15) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::Star14) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kStar14)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::Star14) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::Star13) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kStar13)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::Star13) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::Star12) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kStar12)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::Star12) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::Star11) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kStar11)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::Star11) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::Star10) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kStar10)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::Star10) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::Star9) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kStar9)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::Star9) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::Star8) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kStar8)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::Star8) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::Star7) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kStar7)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::Star7) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::Star6) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kStar6)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::Star6) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::Star5) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kStar5)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::Star5) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::Star4) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kStar4)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::Star4) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::Star3) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kStar3)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::Star3) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::Star2) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kStar2)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::Star2) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::Star1) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kStar1)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::Star1) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::Star0) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kStar0)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::Star0) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::Illegal) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_i32(
                    &raw mut gtest_ar,
                    c"scorecard[Bytecodes::ToByte(Bytecode::kIllegal)]".as_ptr(),
                    c"1".as_ptr(),
                    vector::<i32, allocator<i32>>::index_mut(
                        &raw mut scorecard,
                        Bytecodes::to_byte(Bytecode::Illegal) as usize,
                    ),
                    &1,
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
                            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                            630,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"BytecodeArrayBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"AllBytecodesGenerated".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 35)).0, get_type_id_bytecode_array_builder_test(), SuiteApiResolver::<BytecodeArrayBuilderTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(), 35), SuiteApiResolver::<BytecodeArrayBuilderTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(), 35), UniquePtrBytecodeArrayBuilderTestAllBytecodesGeneratedTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<BytecodeArrayBuilderTestAllBytecodesGeneratedTest>, UniquePtrBytecodeArrayBuilderTestAllBytecodesGeneratedTest>(TestFactoryImpl::<BytecodeArrayBuilderTestAllBytecodesGeneratedTest>::new_bytecode_array_builder_test_all_bytecodes_generated_test())).0) as *mut TestFactoryBase)
    };
}

impl BytecodeArrayBuilderTestAllBytecodesGeneratedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BytecodeArrayBuilderTest::construct(this as *mut BytecodeArrayBuilderTest);
        *(this as *mut *const rt::Table) = rt::table!(BYTECODE_ARRAY_BUILDER_TEST_ALL_BYTECODES_GENERATED_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BytecodeArrayBuilderTest::destroy(this as *mut BytecodeArrayBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayBuilderTestAllBytecodesGeneratedTestVtable {
    pub destroy: unsafe fn(*mut BytecodeArrayBuilderTestAllBytecodesGeneratedTest),
    pub delete: unsafe fn(*mut BytecodeArrayBuilderTestAllBytecodesGeneratedTest),
    pub set_up: unsafe fn(*mut BytecodeArrayBuilderTestAllBytecodesGeneratedTest),
    pub tear_down: unsafe fn(*mut BytecodeArrayBuilderTestAllBytecodesGeneratedTest),
    pub test_body: unsafe fn(*mut BytecodeArrayBuilderTestAllBytecodesGeneratedTest),
    pub setup: unsafe fn(*mut BytecodeArrayBuilderTestAllBytecodesGeneratedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_ARRAY_BUILDER_TEST_ALL_BYTECODES_GENERATED_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeArrayBuilderTestAllBytecodesGeneratedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeArrayBuilderTestAllBytecodesGeneratedTestVtable {
        destroy: BytecodeArrayBuilderTestAllBytecodesGeneratedTest::destroy,
        delete: |p0| unsafe {
            BytecodeArrayBuilderTestAllBytecodesGeneratedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BytecodeArrayBuilderTestAllBytecodesGeneratedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayBuilderTestFrameSizesLookGoodTest {
    pub base: BytecodeArrayBuilderTest,
}

impl BytecodeArrayBuilderTestFrameSizesLookGoodTest {
    pub unsafe fn test_body(this: *mut Self) {
        for locals in 0..5i32 {
            for temps in 0..3i32 {
                rt::object!(
                    builder = BytecodeArrayBuilder::construct_with_zone(
                        TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                        1,
                        locals,
                        std::ptr::null_mut::<FeedbackVectorSpec>(),
                        RecordingMode::RECORD_SOURCE_POSITIONS
                    )
                );
                let allocator = BytecodeArrayBuilder::register_allocator_mut(builder);
                for i in 0..locals {
                    BytecodeArrayBuilder::load_literal(builder, Smi::zero());
                    BytecodeArrayBuilder::store_accumulator_in_register(builder, Register::new(i));
                }
                for _ in 0..temps {
                    let temp = BytecodeRegisterAllocator::new_register(allocator);
                    BytecodeArrayBuilder::load_literal(builder, Smi::zero());
                    BytecodeArrayBuilder::store_accumulator_in_register(builder, temp);
                    // Ensure temporaries are used so not optimized away by the
                    // register optimizer.
                    BytecodeArrayBuilder::store_accumulator_in_register(BytecodeArrayBuilder::to_name(builder), temp);
                }
                BytecodeArrayBuilder::return_(builder);
                let the_array = DirectHandle::<BytecodeArray>::from_handle(BytecodeArrayBuilder::to_bytecode_array::<
                    Isolate,
                    Factory,
                >(
                    builder,
                    InternalTestWithIsolate::isolate(this as *const InternalTestWithIsolate),
                ));
                let total_registers = locals + temps;
                check_eq!(
                    BytecodeArray::frame_size(the_array.arrow().arrow().arrow()),
                    total_registers * SYSTEM_POINTER_SIZE,
                    c"the_array->frame_size() == total_registers * kSystemPointerSize"
                );
            }
        }
    }
}

pub static BYTECODE_ARRAY_BUILDER_TEST_FRAME_SIZES_LOOK_GOOD_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_bytecode_array_builder_test_frame_sizes_look_good_test_test_info() {
    *BYTECODE_ARRAY_BUILDER_TEST_FRAME_SIZES_LOOK_GOOD_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"BytecodeArrayBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"FrameSizesLookGood".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 634)).0, get_type_id_bytecode_array_builder_test(), SuiteApiResolver::<BytecodeArrayBuilderTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(), 634), SuiteApiResolver::<BytecodeArrayBuilderTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(), 634), UniquePtrBytecodeArrayBuilderTestFrameSizesLookGoodTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<BytecodeArrayBuilderTestFrameSizesLookGoodTest>, UniquePtrBytecodeArrayBuilderTestFrameSizesLookGoodTest>(TestFactoryImpl::<BytecodeArrayBuilderTestFrameSizesLookGoodTest>::new_bytecode_array_builder_test_frame_sizes_look_good_test())).0) as *mut TestFactoryBase)
    };
}

impl BytecodeArrayBuilderTestFrameSizesLookGoodTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BytecodeArrayBuilderTest::construct(this as *mut BytecodeArrayBuilderTest);
        *(this as *mut *const rt::Table) = rt::table!(BYTECODE_ARRAY_BUILDER_TEST_FRAME_SIZES_LOOK_GOOD_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BytecodeArrayBuilderTest::destroy(this as *mut BytecodeArrayBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayBuilderTestFrameSizesLookGoodTestVtable {
    pub destroy: unsafe fn(*mut BytecodeArrayBuilderTestFrameSizesLookGoodTest),
    pub delete: unsafe fn(*mut BytecodeArrayBuilderTestFrameSizesLookGoodTest),
    pub set_up: unsafe fn(*mut BytecodeArrayBuilderTestFrameSizesLookGoodTest),
    pub tear_down: unsafe fn(*mut BytecodeArrayBuilderTestFrameSizesLookGoodTest),
    pub test_body: unsafe fn(*mut BytecodeArrayBuilderTestFrameSizesLookGoodTest),
    pub setup: unsafe fn(*mut BytecodeArrayBuilderTestFrameSizesLookGoodTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_ARRAY_BUILDER_TEST_FRAME_SIZES_LOOK_GOOD_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeArrayBuilderTestFrameSizesLookGoodTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeArrayBuilderTestFrameSizesLookGoodTestVtable {
        destroy: BytecodeArrayBuilderTestFrameSizesLookGoodTest::destroy,
        delete: |p0| unsafe {
            BytecodeArrayBuilderTestFrameSizesLookGoodTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BytecodeArrayBuilderTestFrameSizesLookGoodTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayBuilderTestRegisterValuesTest {
    pub base: BytecodeArrayBuilderTest,
}

impl BytecodeArrayBuilderTestRegisterValuesTest {
    pub unsafe fn test_body(this: *mut Self) {
        let index: i32 = 1;
        let the_register = Register::new(index);
        check_eq!(the_register.index(), index, c"the_register.index() == index");
        let actual_operand = the_register.to_operand();
        let actual_index = Register::from_operand(actual_operand).index();
        check_eq!(actual_index, index, c"actual_index == index");
    }
}

pub static BYTECODE_ARRAY_BUILDER_TEST_REGISTER_VALUES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_bytecode_array_builder_test_register_values_test_test_info() {
    *BYTECODE_ARRAY_BUILDER_TEST_REGISTER_VALUES_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"BytecodeArrayBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RegisterValues".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 661)).0, get_type_id_bytecode_array_builder_test(), SuiteApiResolver::<BytecodeArrayBuilderTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(), 661), SuiteApiResolver::<BytecodeArrayBuilderTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(), 661), UniquePtrBytecodeArrayBuilderTestRegisterValuesTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<BytecodeArrayBuilderTestRegisterValuesTest>, UniquePtrBytecodeArrayBuilderTestRegisterValuesTest>(TestFactoryImpl::<BytecodeArrayBuilderTestRegisterValuesTest>::new_bytecode_array_builder_test_register_values_test())).0) as *mut TestFactoryBase)
    };
}

impl BytecodeArrayBuilderTestRegisterValuesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BytecodeArrayBuilderTest::construct(this as *mut BytecodeArrayBuilderTest);
        *(this as *mut *const rt::Table) = rt::table!(BYTECODE_ARRAY_BUILDER_TEST_REGISTER_VALUES_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BytecodeArrayBuilderTest::destroy(this as *mut BytecodeArrayBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayBuilderTestRegisterValuesTestVtable {
    pub destroy: unsafe fn(*mut BytecodeArrayBuilderTestRegisterValuesTest),
    pub delete: unsafe fn(*mut BytecodeArrayBuilderTestRegisterValuesTest),
    pub set_up: unsafe fn(*mut BytecodeArrayBuilderTestRegisterValuesTest),
    pub tear_down: unsafe fn(*mut BytecodeArrayBuilderTestRegisterValuesTest),
    pub test_body: unsafe fn(*mut BytecodeArrayBuilderTestRegisterValuesTest),
    pub setup: unsafe fn(*mut BytecodeArrayBuilderTestRegisterValuesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_ARRAY_BUILDER_TEST_REGISTER_VALUES_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeArrayBuilderTestRegisterValuesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeArrayBuilderTestRegisterValuesTestVtable {
        destroy: BytecodeArrayBuilderTestRegisterValuesTest::destroy,
        delete: |p0| unsafe {
            BytecodeArrayBuilderTestRegisterValuesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BytecodeArrayBuilderTestRegisterValuesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayBuilderTestParametersTest {
    pub base: BytecodeArrayBuilderTest,
}

impl BytecodeArrayBuilderTestParametersTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            builder = BytecodeArrayBuilder::construct_with_zone(
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                10,
                0,
                std::ptr::null_mut::<FeedbackVectorSpec>(),
                RecordingMode::RECORD_SOURCE_POSITIONS
            )
        );
        let receiver = BytecodeArrayBuilder::receiver(builder);
        let param8 = BytecodeArrayBuilder::parameter(builder, 8);
        check_eq!(receiver.index().wrapping_sub(param8.index()), 9, c"receiver.index() - param8.index() == 9");
    }
}

pub static BYTECODE_ARRAY_BUILDER_TEST_PARAMETERS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_bytecode_array_builder_test_parameters_test_test_info() {
    *BYTECODE_ARRAY_BUILDER_TEST_PARAMETERS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"BytecodeArrayBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"Parameters".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 672)).0, get_type_id_bytecode_array_builder_test(), SuiteApiResolver::<BytecodeArrayBuilderTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(), 672), SuiteApiResolver::<BytecodeArrayBuilderTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(), 672), UniquePtrBytecodeArrayBuilderTestParametersTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<BytecodeArrayBuilderTestParametersTest>, UniquePtrBytecodeArrayBuilderTestParametersTest>(TestFactoryImpl::<BytecodeArrayBuilderTestParametersTest>::new_bytecode_array_builder_test_parameters_test())).0) as *mut TestFactoryBase)
    };
}

impl BytecodeArrayBuilderTestParametersTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BytecodeArrayBuilderTest::construct(this as *mut BytecodeArrayBuilderTest);
        *(this as *mut *const rt::Table) = rt::table!(BYTECODE_ARRAY_BUILDER_TEST_PARAMETERS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BytecodeArrayBuilderTest::destroy(this as *mut BytecodeArrayBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayBuilderTestParametersTestVtable {
    pub destroy: unsafe fn(*mut BytecodeArrayBuilderTestParametersTest),
    pub delete: unsafe fn(*mut BytecodeArrayBuilderTestParametersTest),
    pub set_up: unsafe fn(*mut BytecodeArrayBuilderTestParametersTest),
    pub tear_down: unsafe fn(*mut BytecodeArrayBuilderTestParametersTest),
    pub test_body: unsafe fn(*mut BytecodeArrayBuilderTestParametersTest),
    pub setup: unsafe fn(*mut BytecodeArrayBuilderTestParametersTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_ARRAY_BUILDER_TEST_PARAMETERS_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeArrayBuilderTestParametersTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeArrayBuilderTestParametersTestVtable {
        destroy: BytecodeArrayBuilderTestParametersTest::destroy,
        delete: |p0| unsafe {
            BytecodeArrayBuilderTestParametersTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BytecodeArrayBuilderTestParametersTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayBuilderTestConstantsTest {
    pub base: BytecodeArrayBuilderTest,
}

impl BytecodeArrayBuilderTestConstantsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            builder = BytecodeArrayBuilder::construct_with_zone(
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                1,
                0,
                std::ptr::null_mut::<FeedbackVectorSpec>(),
                RecordingMode::RECORD_SOURCE_POSITIONS
            )
        );
        rt::object!(
            ast_factory = AstValueFactory::construct(
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                Isolate::ast_string_constants(InternalTestWithIsolate::isolate(this as *const InternalTestWithIsolate)),
                HashSeed::from_isolate(InternalTestWithIsolate::isolate(this as *const InternalTestWithIsolate))
            )
        );
        let heap_num_1: f64 = 3.14;
        let heap_num_2: f64 = 5.2;
        let nan: f64 = f64::NAN;
        let string = AstValueFactory::get_one_byte_string_str(ast_factory, c"foo".as_ptr());
        let string_copy = AstValueFactory::get_one_byte_string_str(ast_factory, c"foo".as_ptr());
        BytecodeArrayBuilder::return_(BytecodeArrayBuilder::load_literal_f64(
            BytecodeArrayBuilder::load_literal_f64(
                BytecodeArrayBuilder::load_literal_ast_raw_string(
                    BytecodeArrayBuilder::load_literal_f64(
                        BytecodeArrayBuilder::load_literal_f64(
                            BytecodeArrayBuilder::load_literal_f64(
                                BytecodeArrayBuilder::load_literal_ast_raw_string(
                                    BytecodeArrayBuilder::load_literal_f64(
                                        BytecodeArrayBuilder::load_literal_f64(builder, heap_num_1),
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
        AstValueFactory::internalize::<Isolate, Factory>(
            ast_factory,
            InternalTestWithIsolate::isolate(this as *const InternalTestWithIsolate),
        );
        let array =
            DirectHandle::<BytecodeArray>::from_handle(BytecodeArrayBuilder::to_bytecode_array::<Isolate, Factory>(
                builder,
                InternalTestWithIsolate::isolate(this as *const InternalTestWithIsolate),
            ));
        // Should only have one entry for each identical constant.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"4u".as_ptr(),
                c"array->constant_pool()->length().value()".as_ptr(),
                &4,
                SafeHeapObjectSize::value_move(&mut TrustedFixedArrayBase::length(
                    BytecodeArray::constant_pool(array.arrow().arrow().arrow()).arrow() as *const TrustedFixedArrayBase,
                )),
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
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(),
                        705,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static BYTECODE_ARRAY_BUILDER_TEST_CONSTANTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_bytecode_array_builder_test_constants_test_test_info() {
    *BYTECODE_ARRAY_BUILDER_TEST_CONSTANTS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"BytecodeArrayBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"Constants".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 680)).0, get_type_id_bytecode_array_builder_test(), SuiteApiResolver::<BytecodeArrayBuilderTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(), 680), SuiteApiResolver::<BytecodeArrayBuilderTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(), 680), UniquePtrBytecodeArrayBuilderTestConstantsTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<BytecodeArrayBuilderTestConstantsTest>, UniquePtrBytecodeArrayBuilderTestConstantsTest>(TestFactoryImpl::<BytecodeArrayBuilderTestConstantsTest>::new_bytecode_array_builder_test_constants_test())).0) as *mut TestFactoryBase)
    };
}

impl BytecodeArrayBuilderTestConstantsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BytecodeArrayBuilderTest::construct(this as *mut BytecodeArrayBuilderTest);
        *(this as *mut *const rt::Table) = rt::table!(BYTECODE_ARRAY_BUILDER_TEST_CONSTANTS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BytecodeArrayBuilderTest::destroy(this as *mut BytecodeArrayBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayBuilderTestConstantsTestVtable {
    pub destroy: unsafe fn(*mut BytecodeArrayBuilderTestConstantsTest),
    pub delete: unsafe fn(*mut BytecodeArrayBuilderTestConstantsTest),
    pub set_up: unsafe fn(*mut BytecodeArrayBuilderTestConstantsTest),
    pub tear_down: unsafe fn(*mut BytecodeArrayBuilderTestConstantsTest),
    pub test_body: unsafe fn(*mut BytecodeArrayBuilderTestConstantsTest),
    pub setup: unsafe fn(*mut BytecodeArrayBuilderTestConstantsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_ARRAY_BUILDER_TEST_CONSTANTS_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeArrayBuilderTestConstantsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeArrayBuilderTestConstantsTestVtable {
        destroy: BytecodeArrayBuilderTestConstantsTest::destroy,
        delete: |p0| unsafe {
            BytecodeArrayBuilderTestConstantsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BytecodeArrayBuilderTestConstantsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayBuilderTestForwardJumpsTest {
    pub base: BytecodeArrayBuilderTest,
}

impl BytecodeArrayBuilderTestForwardJumpsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            builder = BytecodeArrayBuilder::construct_with_zone(
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                1,
                1,
                std::ptr::null_mut::<FeedbackVectorSpec>(),
                RecordingMode::RECORD_SOURCE_POSITIONS
            )
        );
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
        BytecodeArrayBuilder::jump_if_false(BytecodeArrayBuilder::binary_operation(BytecodeArrayBuilder::jump_if_true(BytecodeArrayBuilder::binary_operation(BytecodeArrayBuilder::jump_if_false(BytecodeArrayBuilder::compare_operation(BytecodeArrayBuilder::jump_if_true(BytecodeArrayBuilder::compare_operation(BytecodeArrayBuilder::bind(BytecodeArrayBuilder::jump(BytecodeArrayBuilder::jump_if_null(BytecodeArrayBuilder::bind(BytecodeArrayBuilder::bind(BytecodeArrayBuilder::bind(BytecodeArrayBuilder::bind(BytecodeArrayBuilder::bind(BytecodeArrayBuilder::jump_if_false(BytecodeArrayBuilder::binary_operation(BytecodeArrayBuilder::jump_if_true(BytecodeArrayBuilder::binary_operation(BytecodeArrayBuilder::jump_if_false(BytecodeArrayBuilder::compare_operation(BytecodeArrayBuilder::jump_if_true(BytecodeArrayBuilder::compare_operation(BytecodeArrayBuilder::bind(BytecodeArrayBuilder::jump(BytecodeArrayBuilder::jump_if_null(builder, &raw mut after_jump_near0), &raw mut near0), &raw mut after_jump_near0), TokenValue::Eq, reg, FEEDBACK_IS_EMBEDDED), ToBooleanMode::AlreadyBoolean, &raw mut near1), TokenValue::Eq, reg, FEEDBACK_IS_EMBEDDED), ToBooleanMode::AlreadyBoolean, &raw mut near2), TokenValue::Add, reg, FEEDBACK_IS_EMBEDDED), ToBooleanMode::ConvertToBoolean, &raw mut near3), TokenValue::Add, reg, FEEDBACK_IS_EMBEDDED), ToBooleanMode::ConvertToBoolean, &raw mut near4), &raw mut near0), &raw mut near1), &raw mut near2), &raw mut near3), &raw mut near4), &raw mut after_jump_far0), &raw mut far0), &raw mut after_jump_far0), TokenValue::Eq, reg, FEEDBACK_IS_EMBEDDED), ToBooleanMode::AlreadyBoolean, &raw mut far1), TokenValue::Eq, reg, FEEDBACK_IS_EMBEDDED), ToBooleanMode::AlreadyBoolean, &raw mut far2), TokenValue::Add, reg, FEEDBACK_IS_EMBEDDED), ToBooleanMode::ConvertToBoolean, &raw mut far3), TokenValue::Add, reg, FEEDBACK_IS_EMBEDDED), ToBooleanMode::ConvertToBoolean, &raw mut far4);
        for _ in 0..FAR_JUMP_DISTANCE - 22 {
            BytecodeArrayBuilder::debugger(builder);
        }
        BytecodeArrayBuilder::bind(
            BytecodeArrayBuilder::bind(
                BytecodeArrayBuilder::bind(
                    BytecodeArrayBuilder::bind(BytecodeArrayBuilder::bind(builder, &raw mut far0), &raw mut far1),
                    &raw mut far2,
                ),
                &raw mut far3,
            ),
            &raw mut far4,
        );
        BytecodeArrayBuilder::return_(builder);
        let array = BytecodeArrayBuilder::to_bytecode_array::<Isolate, Factory>(
            builder,
            InternalTestWithIsolate::isolate(this as *const InternalTestWithIsolate),
        );
        rt::object!(iterator = BytecodeArrayIterator::construct(array, 0));
        // Ignore jump_if_null operation.
        BytecodeArrayIterator::advance(iterator);
        let _cmp = cmp_eq_impl_bytecode(BytecodeArrayIterator::current_bytecode(iterator), Bytecode::Jump);
        rt::check!(_cmp, v8_fatal, c"iterator.current_bytecode() == Bytecode::kJump");
        let _cmp = cmp_eq_impl_i32_lhs::<u32>(BytecodeArrayIterator::get_unsigned_immediate_operand(iterator, 0), 22);
        rt::check!(_cmp, v8_fatal, c"iterator.GetUnsignedImmediateOperand(0) == 22");
        BytecodeArrayIterator::advance(iterator);
        // Ignore compare operation.
        BytecodeArrayIterator::advance(iterator);
        let _cmp = cmp_eq_impl_bytecode(BytecodeArrayIterator::current_bytecode(iterator), Bytecode::JumpIfTrue);
        rt::check!(_cmp, v8_fatal, c"iterator.current_bytecode() == Bytecode::kJumpIfTrue");
        let _cmp = cmp_eq_impl_i32_lhs::<u32>(BytecodeArrayIterator::get_unsigned_immediate_operand(iterator, 0), 17);
        rt::check!(_cmp, v8_fatal, c"iterator.GetUnsignedImmediateOperand(0) == 17");
        BytecodeArrayIterator::advance(iterator);
        // Ignore compare operation.
        BytecodeArrayIterator::advance(iterator);
        let _cmp = cmp_eq_impl_bytecode(BytecodeArrayIterator::current_bytecode(iterator), Bytecode::JumpIfFalse);
        rt::check!(_cmp, v8_fatal, c"iterator.current_bytecode() == Bytecode::kJumpIfFalse");
        let _cmp = cmp_eq_impl_i32_lhs::<u32>(BytecodeArrayIterator::get_unsigned_immediate_operand(iterator, 0), 12);
        rt::check!(_cmp, v8_fatal, c"iterator.GetUnsignedImmediateOperand(0) == 12");
        BytecodeArrayIterator::advance(iterator);
        // Ignore add operation.
        BytecodeArrayIterator::advance(iterator);
        let _cmp =
            cmp_eq_impl_bytecode(BytecodeArrayIterator::current_bytecode(iterator), Bytecode::JumpIfToBooleanTrue);
        rt::check!(_cmp, v8_fatal, c"iterator.current_bytecode() == Bytecode::kJumpIfToBooleanTrue");
        let _cmp = cmp_eq_impl_i32_lhs::<u32>(BytecodeArrayIterator::get_unsigned_immediate_operand(iterator, 0), 7);
        rt::check!(_cmp, v8_fatal, c"iterator.GetUnsignedImmediateOperand(0) == 7");
        BytecodeArrayIterator::advance(iterator);
        // Ignore add operation.
        BytecodeArrayIterator::advance(iterator);
        let _cmp =
            cmp_eq_impl_bytecode(BytecodeArrayIterator::current_bytecode(iterator), Bytecode::JumpIfToBooleanFalse);
        rt::check!(_cmp, v8_fatal, c"iterator.current_bytecode() == Bytecode::kJumpIfToBooleanFalse");
        let _cmp = cmp_eq_impl_i32_lhs::<u32>(BytecodeArrayIterator::get_unsigned_immediate_operand(iterator, 0), 2);
        rt::check!(_cmp, v8_fatal, c"iterator.GetUnsignedImmediateOperand(0) == 2");
        BytecodeArrayIterator::advance(iterator);
        // Ignore jump_if_null operation.
        BytecodeArrayIterator::advance(iterator);
        let _cmp = cmp_eq_impl_bytecode(BytecodeArrayIterator::current_bytecode(iterator), Bytecode::JumpConstant);
        rt::check!(_cmp, v8_fatal, c"iterator.current_bytecode() == Bytecode::kJumpConstant");
        let _cmp = cmp_eq_impl_object_smi(
            BytecodeArrayIterator::get_constant_for_operand(
                iterator,
                0,
                InternalTestWithIsolate::isolate(this as *const InternalTestWithIsolate),
            )
            .deref_object(),
            Smi::from_int(FAR_JUMP_DISTANCE),
        );
        rt::check!(
            _cmp,
            v8_fatal,
            c"*(iterator.GetConstantForOperand(0, isolate())) == Smi::FromInt(kFarJumpDistance)"
        );
        BytecodeArrayIterator::advance(iterator);
        // Ignore compare operation.
        BytecodeArrayIterator::advance(iterator);
        let _cmp =
            cmp_eq_impl_bytecode(BytecodeArrayIterator::current_bytecode(iterator), Bytecode::JumpIfTrueConstant);
        rt::check!(_cmp, v8_fatal, c"iterator.current_bytecode() == Bytecode::kJumpIfTrueConstant");
        let _cmp = cmp_eq_impl_object_smi(
            BytecodeArrayIterator::get_constant_for_operand(
                iterator,
                0,
                InternalTestWithIsolate::isolate(this as *const InternalTestWithIsolate),
            )
            .deref_object(),
            Smi::from_int(FAR_JUMP_DISTANCE - 5),
        );
        rt::check!(
            _cmp,
            v8_fatal,
            c"*(iterator.GetConstantForOperand(0, isolate())) == Smi::FromInt(kFarJumpDistance - 5)"
        );
        BytecodeArrayIterator::advance(iterator);
        // Ignore compare operation.
        BytecodeArrayIterator::advance(iterator);
        let _cmp =
            cmp_eq_impl_bytecode(BytecodeArrayIterator::current_bytecode(iterator), Bytecode::JumpIfFalseConstant);
        rt::check!(_cmp, v8_fatal, c"iterator.current_bytecode() == Bytecode::kJumpIfFalseConstant");
        let _cmp = cmp_eq_impl_object_smi(
            BytecodeArrayIterator::get_constant_for_operand(
                iterator,
                0,
                InternalTestWithIsolate::isolate(this as *const InternalTestWithIsolate),
            )
            .deref_object(),
            Smi::from_int(FAR_JUMP_DISTANCE - 10),
        );
        rt::check!(
            _cmp,
            v8_fatal,
            c"*(iterator.GetConstantForOperand(0, isolate())) == Smi::FromInt(kFarJumpDistance - 10)"
        );
        BytecodeArrayIterator::advance(iterator);
        // Ignore add operation.
        BytecodeArrayIterator::advance(iterator);
        let _cmp = cmp_eq_impl_bytecode(
            BytecodeArrayIterator::current_bytecode(iterator),
            Bytecode::JumpIfToBooleanTrueConstant,
        );
        rt::check!(_cmp, v8_fatal, c"iterator.current_bytecode() == Bytecode::kJumpIfToBooleanTrueConstant");
        let _cmp = cmp_eq_impl_object_smi(
            BytecodeArrayIterator::get_constant_for_operand(
                iterator,
                0,
                InternalTestWithIsolate::isolate(this as *const InternalTestWithIsolate),
            )
            .deref_object(),
            Smi::from_int(FAR_JUMP_DISTANCE - 15),
        );
        rt::check!(
            _cmp,
            v8_fatal,
            c"*(iterator.GetConstantForOperand(0, isolate())) == Smi::FromInt(kFarJumpDistance - 15)"
        );
        BytecodeArrayIterator::advance(iterator);
        // Ignore add operation.
        BytecodeArrayIterator::advance(iterator);
        let _cmp = cmp_eq_impl_bytecode(
            BytecodeArrayIterator::current_bytecode(iterator),
            Bytecode::JumpIfToBooleanFalseConstant,
        );
        rt::check!(_cmp, v8_fatal, c"iterator.current_bytecode() == Bytecode::kJumpIfToBooleanFalseConstant");
        let _cmp = cmp_eq_impl_object_smi(
            BytecodeArrayIterator::get_constant_for_operand(
                iterator,
                0,
                InternalTestWithIsolate::isolate(this as *const InternalTestWithIsolate),
            )
            .deref_object(),
            Smi::from_int(FAR_JUMP_DISTANCE - 20),
        );
        rt::check!(
            _cmp,
            v8_fatal,
            c"*(iterator.GetConstantForOperand(0, isolate())) == Smi::FromInt(kFarJumpDistance - 20)"
        );
        BytecodeArrayIterator::advance(iterator);
    }
}

pub static BYTECODE_ARRAY_BUILDER_TEST_FORWARD_JUMPS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_bytecode_array_builder_test_forward_jumps_test_test_info() {
    *BYTECODE_ARRAY_BUILDER_TEST_FORWARD_JUMPS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"BytecodeArrayBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ForwardJumps".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 708)).0, get_type_id_bytecode_array_builder_test(), SuiteApiResolver::<BytecodeArrayBuilderTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(), 708), SuiteApiResolver::<BytecodeArrayBuilderTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(), 708), UniquePtrBytecodeArrayBuilderTestForwardJumpsTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<BytecodeArrayBuilderTestForwardJumpsTest>, UniquePtrBytecodeArrayBuilderTestForwardJumpsTest>(TestFactoryImpl::<BytecodeArrayBuilderTestForwardJumpsTest>::new_bytecode_array_builder_test_forward_jumps_test())).0) as *mut TestFactoryBase)
    };
}

pub const FAR_JUMP_DISTANCE: i32 = 256 + 20;

impl BytecodeArrayBuilderTestForwardJumpsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BytecodeArrayBuilderTest::construct(this as *mut BytecodeArrayBuilderTest);
        *(this as *mut *const rt::Table) = rt::table!(BYTECODE_ARRAY_BUILDER_TEST_FORWARD_JUMPS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BytecodeArrayBuilderTest::destroy(this as *mut BytecodeArrayBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayBuilderTestForwardJumpsTestVtable {
    pub destroy: unsafe fn(*mut BytecodeArrayBuilderTestForwardJumpsTest),
    pub delete: unsafe fn(*mut BytecodeArrayBuilderTestForwardJumpsTest),
    pub set_up: unsafe fn(*mut BytecodeArrayBuilderTestForwardJumpsTest),
    pub tear_down: unsafe fn(*mut BytecodeArrayBuilderTestForwardJumpsTest),
    pub test_body: unsafe fn(*mut BytecodeArrayBuilderTestForwardJumpsTest),
    pub setup: unsafe fn(*mut BytecodeArrayBuilderTestForwardJumpsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_ARRAY_BUILDER_TEST_FORWARD_JUMPS_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeArrayBuilderTestForwardJumpsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeArrayBuilderTestForwardJumpsTestVtable {
        destroy: BytecodeArrayBuilderTestForwardJumpsTest::destroy,
        delete: |p0| unsafe {
            BytecodeArrayBuilderTestForwardJumpsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BytecodeArrayBuilderTestForwardJumpsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayBuilderTestBackwardJumpsTest {
    pub base: BytecodeArrayBuilderTest,
}

impl BytecodeArrayBuilderTestBackwardJumpsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            builder = BytecodeArrayBuilder::construct_with_zone(
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                1,
                1,
                std::ptr::null_mut::<FeedbackVectorSpec>(),
                RecordingMode::RECORD_SOURCE_POSITIONS
            )
        );
        let mut end = BytecodeLabel::new();
        BytecodeArrayBuilder::jump_if_null(builder, &raw mut end);
        let mut after_loop = BytecodeLabel::new();
        // Conditional jump to force the code after the JumpLoop to be live.
        // Technically this jump is illegal because it's jumping into the middle of
        // the subsequent loops, but that's ok for this unit test.
        let mut loop_header = BytecodeLoopHeader::new();
        BytecodeArrayBuilder::bind(
            BytecodeArrayBuilder::jump_loop(
                BytecodeArrayBuilder::bind_bytecode_loop_header(
                    BytecodeArrayBuilder::jump_if_null(builder, &raw mut after_loop),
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
            BytecodeArrayBuilder::bind(
                BytecodeArrayBuilder::jump_loop(
                    BytecodeArrayBuilder::jump_if_null(builder, &raw mut also_after_loop),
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
            BytecodeArrayBuilder::debugger(builder);
        }
        BytecodeArrayBuilder::jump_loop(builder, &raw mut loop_header, 0, 0, 0);
        BytecodeArrayBuilder::bind(builder, &raw mut end);
        BytecodeArrayBuilder::return_(builder);
        let array = BytecodeArrayBuilder::to_bytecode_array::<Isolate, Factory>(
            builder,
            InternalTestWithIsolate::isolate(this as *const InternalTestWithIsolate),
        );
        rt::object!(iterator = BytecodeArrayIterator::construct(array, 0));
        // Ignore the jump_if_null to the end
        BytecodeArrayIterator::advance(iterator);
        // Ignore the jump_if_null to after the first JumpLoop
        BytecodeArrayIterator::advance(iterator);
        let _cmp = cmp_eq_impl_bytecode(BytecodeArrayIterator::current_bytecode(iterator), Bytecode::JumpLoop);
        rt::check!(_cmp, v8_fatal, c"iterator.current_bytecode() == Bytecode::kJumpLoop");
        let _cmp = cmp_eq_impl_i32_lhs::<u32>(BytecodeArrayIterator::get_unsigned_immediate_operand(iterator, 0), 0);
        rt::check!(_cmp, v8_fatal, c"iterator.GetUnsignedImmediateOperand(0) == 0");
        BytecodeArrayIterator::advance(iterator);
        for i in 0..42u32 {
            // Ignore the jump_if_null to after the JumpLoop
            BytecodeArrayIterator::advance(iterator);
            let _cmp = cmp_eq_impl_bytecode(BytecodeArrayIterator::current_bytecode(iterator), Bytecode::JumpLoop);
            rt::check!(_cmp, v8_fatal, c"iterator.current_bytecode() == Bytecode::kJumpLoop");
            let _cmp = cmp_eq_impl_2(BytecodeArrayIterator::current_operand_scale(iterator), operand_scale::SINGLE);
            rt::check!(_cmp, v8_fatal, c"iterator.current_operand_scale() == OperandScale::kSingle");
            // offset of 6 (because JumpLoop takes three immediate operands and
            // jump_if_null takes 1)
            check_eq!(
                Bytecodes::number_of_operands(Bytecode::JumpLoop),
                3,
                c"Bytecodes::NumberOfOperands(Bytecode::kJumpLoop) == 3"
            );
            check_eq_2!(
                BytecodeArrayIterator::get_unsigned_immediate_operand(iterator, 0),
                i * 6 + 6,
                c"iterator.GetUnsignedImmediateOperand(0) == i * 6 + 6"
            );
            BytecodeArrayIterator::advance(iterator);
        }
        // Check padding to force wide backwards jumps.
        for _ in 0..256i32 {
            let _cmp = cmp_eq_impl_bytecode(BytecodeArrayIterator::current_bytecode(iterator), Bytecode::Debugger);
            rt::check!(_cmp, v8_fatal, c"iterator.current_bytecode() == Bytecode::kDebugger");
            BytecodeArrayIterator::advance(iterator);
        }
        let _cmp = cmp_eq_impl_bytecode(BytecodeArrayIterator::current_bytecode(iterator), Bytecode::JumpLoop);
        rt::check!(_cmp, v8_fatal, c"iterator.current_bytecode() == Bytecode::kJumpLoop");
        let _cmp = cmp_eq_impl_2(BytecodeArrayIterator::current_operand_scale(iterator), operand_scale::DOUBLE);
        rt::check!(_cmp, v8_fatal, c"iterator.current_operand_scale() == OperandScale::kDouble");
        let _cmp = cmp_eq_impl_i32_lhs::<u32>(
            BytecodeArrayIterator::get_unsigned_immediate_operand(iterator, 0),
            42 * 6 + 1 + 256 + 4,
        );
        rt::check!(_cmp, v8_fatal, c"iterator.GetUnsignedImmediateOperand(0) == 42 * 6 + 1 + 256 + 4");
        BytecodeArrayIterator::advance(iterator);
        let _cmp = cmp_eq_impl_bytecode(BytecodeArrayIterator::current_bytecode(iterator), Bytecode::Return);
        rt::check!(_cmp, v8_fatal, c"iterator.current_bytecode() == Bytecode::kReturn");
        BytecodeArrayIterator::advance(iterator);
        check!(BytecodeArrayIterator::done(iterator), c"iterator.done()");
    }
}

pub static BYTECODE_ARRAY_BUILDER_TEST_BACKWARD_JUMPS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_bytecode_array_builder_test_backward_jumps_test_test_info() {
    *BYTECODE_ARRAY_BUILDER_TEST_BACKWARD_JUMPS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"BytecodeArrayBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"BackwardJumps".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 833)).0, get_type_id_bytecode_array_builder_test(), SuiteApiResolver::<BytecodeArrayBuilderTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(), 833), SuiteApiResolver::<BytecodeArrayBuilderTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(), 833), UniquePtrBytecodeArrayBuilderTestBackwardJumpsTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<BytecodeArrayBuilderTestBackwardJumpsTest>, UniquePtrBytecodeArrayBuilderTestBackwardJumpsTest>(TestFactoryImpl::<BytecodeArrayBuilderTestBackwardJumpsTest>::new_bytecode_array_builder_test_backward_jumps_test())).0) as *mut TestFactoryBase)
    };
}

impl BytecodeArrayBuilderTestBackwardJumpsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BytecodeArrayBuilderTest::construct(this as *mut BytecodeArrayBuilderTest);
        *(this as *mut *const rt::Table) = rt::table!(BYTECODE_ARRAY_BUILDER_TEST_BACKWARD_JUMPS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BytecodeArrayBuilderTest::destroy(this as *mut BytecodeArrayBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayBuilderTestBackwardJumpsTestVtable {
    pub destroy: unsafe fn(*mut BytecodeArrayBuilderTestBackwardJumpsTest),
    pub delete: unsafe fn(*mut BytecodeArrayBuilderTestBackwardJumpsTest),
    pub set_up: unsafe fn(*mut BytecodeArrayBuilderTestBackwardJumpsTest),
    pub tear_down: unsafe fn(*mut BytecodeArrayBuilderTestBackwardJumpsTest),
    pub test_body: unsafe fn(*mut BytecodeArrayBuilderTestBackwardJumpsTest),
    pub setup: unsafe fn(*mut BytecodeArrayBuilderTestBackwardJumpsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_ARRAY_BUILDER_TEST_BACKWARD_JUMPS_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeArrayBuilderTestBackwardJumpsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeArrayBuilderTestBackwardJumpsTestVtable {
        destroy: BytecodeArrayBuilderTestBackwardJumpsTest::destroy,
        delete: |p0| unsafe {
            BytecodeArrayBuilderTestBackwardJumpsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BytecodeArrayBuilderTestBackwardJumpsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayBuilderTestSmallSwitchTest {
    pub base: BytecodeArrayBuilderTest,
}

impl BytecodeArrayBuilderTestSmallSwitchTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            builder = BytecodeArrayBuilder::construct_with_zone(
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                1,
                1,
                std::ptr::null_mut::<FeedbackVectorSpec>(),
                RecordingMode::RECORD_SOURCE_POSITIONS
            )
        );
        // Small jump table that fits into the single-size constant pool
        let small_jump_table_size: i32 = 5;
        let small_jump_table_base: i32 = -2;
        let small_jump_table =
            BytecodeArrayBuilder::allocate_jump_table(builder, small_jump_table_size, small_jump_table_base);
        BytecodeArrayBuilder::switch_on_smi_no_feedback(
            BytecodeArrayBuilder::load_literal(builder, Smi::from_int(7)),
            small_jump_table,
        );
        for i in 0..small_jump_table_size {
            BytecodeArrayBuilder::debugger(BytecodeArrayBuilder::bind_bytecode_jump_table(
                builder,
                small_jump_table,
                small_jump_table_base + i,
            ));
        }
        BytecodeArrayBuilder::return_(builder);
        let array = BytecodeArrayBuilder::to_bytecode_array::<Isolate, Factory>(
            builder,
            InternalTestWithIsolate::isolate(this as *const InternalTestWithIsolate),
        );
        rt::object!(iterator = BytecodeArrayIterator::construct(array, 0));
        let _cmp = cmp_eq_impl_bytecode(BytecodeArrayIterator::current_bytecode(iterator), Bytecode::LdaSmi);
        rt::check!(_cmp, v8_fatal, c"iterator.current_bytecode() == Bytecode::kLdaSmi");
        BytecodeArrayIterator::advance(iterator);
        let _cmp =
            cmp_eq_impl_bytecode(BytecodeArrayIterator::current_bytecode(iterator), Bytecode::SwitchOnSmiNoFeedback);
        rt::check!(_cmp, v8_fatal, c"iterator.current_bytecode() == Bytecode::kSwitchOnSmiNoFeedback");
        let _cmp = cmp_eq_impl_2(BytecodeArrayIterator::current_operand_scale(iterator), operand_scale::SINGLE);
        rt::check!(_cmp, v8_fatal, c"iterator.current_operand_scale() == OperandScale::kSingle");
        let mut i: i32 = 0;
        let switch_end = BytecodeArrayIterator::current_offset(iterator)
            .wrapping_add(BytecodeArrayIterator::current_bytecode_size(iterator));
        let range = BytecodeArrayIterator::get_jump_table_target_offsets(iterator);
        let mut begin = JumpTableTargetOffsets::begin(&raw const range);
        let end = JumpTableTargetOffsets::end(&raw const range);
        while JumpTableTargetOffsetsIterator::ne(&raw mut begin, &raw const end) {
            let entry = JumpTableTargetOffsetsIterator::deref(&raw mut begin);
            check_eq!(
                entry.case_value,
                small_jump_table_base.wrapping_add(i),
                c"entry.case_value == small_jump_table_base + i"
            );
            check_eq!(entry.target_offset, switch_end.wrapping_add(i), c"entry.target_offset == switch_end + i");
            i = i.wrapping_add(1);
            JumpTableTargetOffsetsIterator::inc(&raw mut begin);
        }
        check_eq!(i, small_jump_table_size, c"i == small_jump_table_size");
        BytecodeArrayIterator::advance(iterator);
        for _ in 0..small_jump_table_size {
            let _cmp = cmp_eq_impl_bytecode(BytecodeArrayIterator::current_bytecode(iterator), Bytecode::Debugger);
            rt::check!(_cmp, v8_fatal, c"iterator.current_bytecode() == Bytecode::kDebugger");
            BytecodeArrayIterator::advance(iterator);
        }
        let _cmp = cmp_eq_impl_bytecode(BytecodeArrayIterator::current_bytecode(iterator), Bytecode::Return);
        rt::check!(_cmp, v8_fatal, c"iterator.current_bytecode() == Bytecode::kReturn");
        BytecodeArrayIterator::advance(iterator);
        check!(BytecodeArrayIterator::done(iterator), c"iterator.done()");
    }
}

pub static BYTECODE_ARRAY_BUILDER_TEST_SMALL_SWITCH_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_bytecode_array_builder_test_small_switch_test_test_info() {
    *BYTECODE_ARRAY_BUILDER_TEST_SMALL_SWITCH_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"BytecodeArrayBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SmallSwitch".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 900)).0, get_type_id_bytecode_array_builder_test(), SuiteApiResolver::<BytecodeArrayBuilderTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(), 900), SuiteApiResolver::<BytecodeArrayBuilderTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(), 900), UniquePtrBytecodeArrayBuilderTestSmallSwitchTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<BytecodeArrayBuilderTestSmallSwitchTest>, UniquePtrBytecodeArrayBuilderTestSmallSwitchTest>(TestFactoryImpl::<BytecodeArrayBuilderTestSmallSwitchTest>::new_bytecode_array_builder_test_small_switch_test())).0) as *mut TestFactoryBase)
    };
}

impl BytecodeArrayBuilderTestSmallSwitchTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BytecodeArrayBuilderTest::construct(this as *mut BytecodeArrayBuilderTest);
        *(this as *mut *const rt::Table) = rt::table!(BYTECODE_ARRAY_BUILDER_TEST_SMALL_SWITCH_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BytecodeArrayBuilderTest::destroy(this as *mut BytecodeArrayBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayBuilderTestSmallSwitchTestVtable {
    pub destroy: unsafe fn(*mut BytecodeArrayBuilderTestSmallSwitchTest),
    pub delete: unsafe fn(*mut BytecodeArrayBuilderTestSmallSwitchTest),
    pub set_up: unsafe fn(*mut BytecodeArrayBuilderTestSmallSwitchTest),
    pub tear_down: unsafe fn(*mut BytecodeArrayBuilderTestSmallSwitchTest),
    pub test_body: unsafe fn(*mut BytecodeArrayBuilderTestSmallSwitchTest),
    pub setup: unsafe fn(*mut BytecodeArrayBuilderTestSmallSwitchTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_ARRAY_BUILDER_TEST_SMALL_SWITCH_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeArrayBuilderTestSmallSwitchTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeArrayBuilderTestSmallSwitchTestVtable {
        destroy: BytecodeArrayBuilderTestSmallSwitchTest::destroy,
        delete: |p0| unsafe {
            BytecodeArrayBuilderTestSmallSwitchTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BytecodeArrayBuilderTestSmallSwitchTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayBuilderTestWideSwitchTest {
    pub base: BytecodeArrayBuilderTest,
}

impl BytecodeArrayBuilderTestWideSwitchTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            builder = BytecodeArrayBuilder::construct_with_zone(
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                1,
                1,
                std::ptr::null_mut::<FeedbackVectorSpec>(),
                RecordingMode::RECORD_SOURCE_POSITIONS
            )
        );
        // Large jump table that requires a wide Switch bytecode.
        let large_jump_table_size: i32 = 256;
        let large_jump_table_base: i32 = -10;
        let large_jump_table =
            BytecodeArrayBuilder::allocate_jump_table(builder, large_jump_table_size, large_jump_table_base);
        BytecodeArrayBuilder::switch_on_smi_no_feedback(
            BytecodeArrayBuilder::load_literal(builder, Smi::from_int(7)),
            large_jump_table,
        );
        for i in 0..large_jump_table_size {
            BytecodeArrayBuilder::debugger(BytecodeArrayBuilder::bind_bytecode_jump_table(
                builder,
                large_jump_table,
                large_jump_table_base + i,
            ));
        }
        BytecodeArrayBuilder::return_(builder);
        let array = BytecodeArrayBuilder::to_bytecode_array::<Isolate, Factory>(
            builder,
            InternalTestWithIsolate::isolate(this as *const InternalTestWithIsolate),
        );
        rt::object!(iterator = BytecodeArrayIterator::construct(array, 0));
        let _cmp = cmp_eq_impl_bytecode(BytecodeArrayIterator::current_bytecode(iterator), Bytecode::LdaSmi);
        rt::check!(_cmp, v8_fatal, c"iterator.current_bytecode() == Bytecode::kLdaSmi");
        BytecodeArrayIterator::advance(iterator);
        let _cmp =
            cmp_eq_impl_bytecode(BytecodeArrayIterator::current_bytecode(iterator), Bytecode::SwitchOnSmiNoFeedback);
        rt::check!(_cmp, v8_fatal, c"iterator.current_bytecode() == Bytecode::kSwitchOnSmiNoFeedback");
        let _cmp = cmp_eq_impl_2(BytecodeArrayIterator::current_operand_scale(iterator), operand_scale::DOUBLE);
        rt::check!(_cmp, v8_fatal, c"iterator.current_operand_scale() == OperandScale::kDouble");
        let mut i: i32 = 0;
        let switch_end = BytecodeArrayIterator::current_offset(iterator)
            .wrapping_add(BytecodeArrayIterator::current_bytecode_size(iterator));
        let range = BytecodeArrayIterator::get_jump_table_target_offsets(iterator);
        let mut begin = JumpTableTargetOffsets::begin(&raw const range);
        let end = JumpTableTargetOffsets::end(&raw const range);
        while JumpTableTargetOffsetsIterator::ne(&raw mut begin, &raw const end) {
            let entry = JumpTableTargetOffsetsIterator::deref(&raw mut begin);
            check_eq!(
                entry.case_value,
                large_jump_table_base.wrapping_add(i),
                c"entry.case_value == large_jump_table_base + i"
            );
            check_eq!(entry.target_offset, switch_end.wrapping_add(i), c"entry.target_offset == switch_end + i");
            i = i.wrapping_add(1);
            JumpTableTargetOffsetsIterator::inc(&raw mut begin);
        }
        check_eq!(i, large_jump_table_size, c"i == large_jump_table_size");
        BytecodeArrayIterator::advance(iterator);
        for _ in 0..large_jump_table_size {
            let _cmp = cmp_eq_impl_bytecode(BytecodeArrayIterator::current_bytecode(iterator), Bytecode::Debugger);
            rt::check!(_cmp, v8_fatal, c"iterator.current_bytecode() == Bytecode::kDebugger");
            BytecodeArrayIterator::advance(iterator);
        }
        let _cmp = cmp_eq_impl_bytecode(BytecodeArrayIterator::current_bytecode(iterator), Bytecode::Return);
        rt::check!(_cmp, v8_fatal, c"iterator.current_bytecode() == Bytecode::kReturn");
        BytecodeArrayIterator::advance(iterator);
        check!(BytecodeArrayIterator::done(iterator), c"iterator.done()");
    }
}

pub static BYTECODE_ARRAY_BUILDER_TEST_WIDE_SWITCH_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_bytecode_array_builder_test_wide_switch_test_test_info() {
    *BYTECODE_ARRAY_BUILDER_TEST_WIDE_SWITCH_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"BytecodeArrayBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"WideSwitch".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 948)).0, get_type_id_bytecode_array_builder_test(), SuiteApiResolver::<BytecodeArrayBuilderTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(), 948), SuiteApiResolver::<BytecodeArrayBuilderTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".as_ptr(), 948), UniquePtrBytecodeArrayBuilderTestWideSwitchTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<BytecodeArrayBuilderTestWideSwitchTest>, UniquePtrBytecodeArrayBuilderTestWideSwitchTest>(TestFactoryImpl::<BytecodeArrayBuilderTestWideSwitchTest>::new_bytecode_array_builder_test_wide_switch_test())).0) as *mut TestFactoryBase)
    };
}

impl BytecodeArrayBuilderTestWideSwitchTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BytecodeArrayBuilderTest::construct(this as *mut BytecodeArrayBuilderTest);
        *(this as *mut *const rt::Table) = rt::table!(BYTECODE_ARRAY_BUILDER_TEST_WIDE_SWITCH_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BytecodeArrayBuilderTest::destroy(this as *mut BytecodeArrayBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayBuilderTestWideSwitchTestVtable {
    pub destroy: unsafe fn(*mut BytecodeArrayBuilderTestWideSwitchTest),
    pub delete: unsafe fn(*mut BytecodeArrayBuilderTestWideSwitchTest),
    pub set_up: unsafe fn(*mut BytecodeArrayBuilderTestWideSwitchTest),
    pub tear_down: unsafe fn(*mut BytecodeArrayBuilderTestWideSwitchTest),
    pub test_body: unsafe fn(*mut BytecodeArrayBuilderTestWideSwitchTest),
    pub setup: unsafe fn(*mut BytecodeArrayBuilderTestWideSwitchTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_ARRAY_BUILDER_TEST_WIDE_SWITCH_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeArrayBuilderTestWideSwitchTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeArrayBuilderTestWideSwitchTestVtable {
        destroy: BytecodeArrayBuilderTestWideSwitchTest::destroy,
        delete: |p0| unsafe {
            BytecodeArrayBuilderTestWideSwitchTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BytecodeArrayBuilderTestWideSwitchTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
