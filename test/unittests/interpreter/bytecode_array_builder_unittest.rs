// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/interpreter/bytecode-array-builder-unittest.cc

use std::ptr;
use crate::lib::memory::{
    UniquePtrBytecodeArrayBuilderTestAllBytecodesGeneratedTest, UniquePtrBytecodeArrayBuilderTestBackwardJumpsTest,
    UniquePtrBytecodeArrayBuilderTestConstantsTest, UniquePtrBytecodeArrayBuilderTestForwardJumpsTest,
    UniquePtrBytecodeArrayBuilderTestFrameSizesLookGoodTest, UniquePtrBytecodeArrayBuilderTestParametersTest,
    UniquePtrBytecodeArrayBuilderTestRegisterValuesTest, UniquePtrBytecodeArrayBuilderTestSmallSwitchTest,
    UniquePtrBytecodeArrayBuilderTestWideSwitchTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::lib::vector::vector;
use crate::src::ast::ast_value_factory::AstValueFactory;
use crate::src::ast::scopes::DeclarationScope;
use crate::src::ast::variables::Variable;
use crate::src::base::flags::{DefineKeyedOwnPropertyFlags, DefineKeyedOwnPropertyInLiteralFlags};
use crate::src::base::logging::{check, check_eq, check_eq_3, v8_fatal};
use crate::src::codegen::bailout_reason::AbortReason;
use crate::src::codegen::source_position_table::RecordingMode;
use crate::src::common::globals::{
    AddStringConstantAndInternalizeVariant, AllocationType, ContextMode, CreateArgumentsType,
    DefineKeyedOwnPropertyFlag, DefineKeyedOwnPropertyInLiteralFlag, FEEDBACK_IS_EMBEDDED, InitializationFlag,
    IsStaticFlag, LanguageMode, LookupHoistingMode, MaybeAssignedFlag, RELAXED_STORE, REPLMode, SYSTEM_POINTER_SIZE,
    ScopeType, TypeofMode, VariableKind, VariableLocation, VariableMode,
};
use crate::src::copies::base::logging::cmp_eq_impl_lhs_object_smi;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::DirectHandle;
use crate::src::interpreter::bytecode_array_builder::{BytecodeArrayBuilder, ToBooleanMode};
use crate::src::interpreter::bytecode_array_iterator::BytecodeArrayIterator;
use crate::src::interpreter::bytecode_flags_and_tokens::{CreateClosureFlags, LiteralFlag};
use crate::src::interpreter::bytecode_label::{BytecodeLabel, BytecodeLoopHeader};
use crate::src::interpreter::bytecode_operands::operand_scale;
use crate::src::interpreter::bytecode_register::{Register, RegisterList};
use crate::src::interpreter::bytecodes::{Bytecode, Bytecodes};
use crate::src::numbers::hash_seed::HashSeed;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::contexts::ContextField;
use crate::src::objects::feedback_vector::FeedbackVectorSpec;
use crate::src::objects::scope_info::ScopeInfoFlags;
use crate::src::objects::smi::Smi;
use crate::src::parsing::token::TokenValue;
use crate::src::runtime::runtime::FunctionId;
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ge_i32;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_bytecode_array_builder_test;
use crate::test_::unittests::interpreter::bytecode_utils::BytecodeUtils;
use crate::test_::unittests::test_utils::{InternalTestWithIsolate, TestWithIsolateAndZone};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_false, expect_true,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayBuilderTest {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(BytecodeArrayBuilderTest, base: TestWithIsolateAndZone);

impl BytecodeArrayBuilderTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(BYTECODE_ARRAY_BUILDER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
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
        type_info: ptr::null(),
        slots: BytecodeArrayBuilderTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayBuilderTestAllBytecodesGeneratedTest {
    pub base: BytecodeArrayBuilderTest,
}

rt::derives!(BytecodeArrayBuilderTestAllBytecodesGeneratedTest, base: BytecodeArrayBuilderTest);

impl BytecodeArrayBuilderTestAllBytecodesGeneratedTest {
    pub unsafe fn test_body(&self) {
        rt::object!(script_context_cells = FlagScope::<bool>::construct(V8_FLAGS.p().script_context_cells.p(), true));
        rt::object!(
            function_context_cells = FlagScope::<bool>::construct(V8_FLAGS.p().function_context_cells.p(), true)
        );
        rt::local!(feedback_spec = FeedbackVectorSpec::construct(self.zone()));
        rt::object!(
            builder = BytecodeArrayBuilder::construct_with_zone(
                self.zone(),
                1,
                131,
                feedback_spec,
                RecordingMode::RECORD_SOURCE_POSITIONS
            )
        );
        let factory = InternalTestWithIsolate::isolate(self).factory();
        rt::object!(
            ast_factory = AstValueFactory::construct(
                self.zone(),
                InternalTestWithIsolate::isolate(self).ast_string_constants(),
                HashSeed::from_isolate(InternalTestWithIsolate::isolate(self))
            )
        );
        rt::local!(scope = DeclarationScope::construct(self.zone(), ast_factory, REPLMode::No));
        let scope_info = factory.new_scope_info::<Isolate>(0, AllocationType::Old);
        let flags = ScopeInfoFlags::new().with_has_context_cells(true);
        scope_info.set_flags(flags, RELAXED_STORE);
        scope_info.set_context_local_count(0);
        scope_info.set_parameter_count(0);
        scope_info.set_position_info_start(0);
        scope_info.set_position_info_end(0);
        scope.set_script_scope_info(scope_info);
        check_eq!(builder.locals_count(), 131, c"builder.locals_count() == 131");
        check_eq!(builder.fixed_register_count(), 131, c"builder.fixed_register_count() == 131");
        let reg = Register::new(0);
        let other = Register::new(reg.index().wrapping_add(1));
        let wide = Register::new(128);
        let empty = RegisterList::new();
        let single = BytecodeUtils::new_register_list(0, 1);
        let pair = BytecodeUtils::new_register_list(0, 2);
        let triple = BytecodeUtils::new_register_list(0, 3);
        let reg_list = BytecodeUtils::new_register_list(0, 10);
        // Emit argument creation operations.
        builder
            .create_arguments(CreateArgumentsType::MappedArguments)
            .create_arguments(CreateArgumentsType::UnmappedArguments)
            .create_arguments(CreateArgumentsType::RestParameter);
        // Emit constant loads.
        // Prevent peephole optimization
        // LdaSmi, Star -> LdrSmi.
        builder
            .load_literal(Smi::zero())
            .store_accumulator_in_register(reg)
            .load_literal(Smi::from_int(8))
            .compare_operation(TokenValue::Eq, reg, FEEDBACK_IS_EMBEDDED)
            .store_accumulator_in_register(reg)
            .load_literal(Smi::from_int(10000000))
            .store_accumulator_in_register(reg)
            .load_literal_ast_raw_string(ast_factory.get_one_byte_string_str(c"A constant".p()))
            .store_accumulator_in_register(reg)
            .load_undefined()
            .store_accumulator_in_register(reg)
            .load_null()
            .store_accumulator_in_register(reg)
            .load_the_hole()
            .store_accumulator_in_register(reg)
            .load_tdz_hole()
            .store_accumulator_in_register(reg)
            .load_true()
            .store_accumulator_in_register(reg)
            .load_false()
            .store_accumulator_in_register(wide);
        // Emit Ldar and Star taking care to foil the register optimizer.
        builder
            .load_accumulator_with_register(other)
            .binary_operation(TokenValue::Add, reg, FEEDBACK_IS_EMBEDDED)
            .store_accumulator_in_register(reg)
            .load_null();
        // The above had a lot of Star0, but we must also emit the rest of
        // the short-star codes.
        for i in 1..16i32 {
            builder.store_accumulator_in_register(Register::new(i));
        }
        // Emit register-register transfer.
        builder.move_register(reg, other);
        builder.move_register(reg, wide);
        let load_global_slot = feedback_spec.add_load_global_ic_slot(TypeofMode::NotInside);
        let load_global_typeof_slot = feedback_spec.add_load_global_ic_slot(TypeofMode::Inside);
        let sloppy_store_global_slot = feedback_spec.add_store_global_ic_slot(LanguageMode::Sloppy);
        let load_slot = feedback_spec.add_load_ic_slot();
        let call_slot = feedback_spec.add_call_ic_slot();
        let keyed_load_slot = feedback_spec.add_keyed_load_ic_slot();
        let sloppy_store_slot = feedback_spec.add_store_ic_slot(LanguageMode::Sloppy);
        let strict_store_slot = feedback_spec.add_store_ic_slot(LanguageMode::Strict);
        let sloppy_keyed_store_slot = feedback_spec.add_keyed_store_ic_slot(LanguageMode::Sloppy);
        let strict_keyed_store_slot = feedback_spec.add_keyed_store_ic_slot(LanguageMode::Strict);
        let define_named_own_slot = feedback_spec.add_define_named_own_ic_slot();
        let store_array_element_slot = feedback_spec.add_store_in_array_literal_ic_slot();
        // Emit global load / store operations.
        let name = ast_factory.get_one_byte_string_str(c"var_name".p());
        builder
            .load_global(name, load_global_slot.to_int(), TypeofMode::NotInside)
            .load_global(name, load_global_typeof_slot.to_int(), TypeofMode::Inside)
            .store_global(name, sloppy_store_global_slot.to_int());
        // Emit context operations.
        let mut var1 = Variable::new(
            scope.cast(),
            name,
            VariableMode::Let,
            VariableKind::NORMAL_VARIABLE,
            InitializationFlag::CreatedInitialized,
            MaybeAssignedFlag::NotAssigned,
            IsStaticFlag::NotStatic,
        );
        var1.allocate_to(VariableLocation::CONTEXT, 1);
        var1.set_maybe_assigned_2();
        let mut var2 = Variable::new(
            scope.cast(),
            name,
            VariableMode::Let,
            VariableKind::NORMAL_VARIABLE,
            InitializationFlag::CreatedInitialized,
            MaybeAssignedFlag::NotAssigned,
            IsStaticFlag::NotStatic,
        );
        var2.allocate_to(VariableLocation::CONTEXT, 1);
        let mut var3 = Variable::new(
            scope.cast(),
            name,
            VariableMode::Let,
            VariableKind::NORMAL_VARIABLE,
            InitializationFlag::CreatedInitialized,
            MaybeAssignedFlag::NotAssigned,
            IsStaticFlag::NotStatic,
        );
        var3.allocate_to(VariableLocation::CONTEXT, 3);
        // Emit context operations which operate on the script context.
        builder
            .push_context(reg)
            .pop_context(reg)
            .load_context_slot(reg, var1.p(), 0)
            .store_context_slot(reg, var1.p(), 0)
            .load_context_slot(reg, var2.p(), 0)
            .store_context_slot(reg, var3.p(), 0);
        // Emit context operations which operate on the local context.
        builder
            .load_context_slot(Register::current_context(), var1.p(), 0)
            .store_context_slot(Register::current_context(), var1.p(), 0)
            .load_context_slot(Register::current_context(), var2.p(), 0)
            .store_context_slot(Register::current_context(), var3.p(), 0)
            .load_context_slot(Register::current_context(), var1.p(), 0);
        // Emit context operations.
        rt::local!(
            fun_scope = DeclarationScope::construct_with_scope_type(
                self.zone(),
                ScopeType::FUNCTION_SCOPE,
                ast_factory,
                scope_info
            )
        );
        let mut fun_var1 = Variable::new(
            fun_scope.cast(),
            name,
            VariableMode::Var,
            VariableKind::NORMAL_VARIABLE,
            InitializationFlag::CreatedInitialized,
            MaybeAssignedFlag::NotAssigned,
            IsStaticFlag::NotStatic,
        );
        fun_var1.allocate_to(VariableLocation::CONTEXT, 1);
        fun_var1.set_maybe_assigned_2();
        let mut fun_var2 = Variable::new(
            fun_scope.cast(),
            name,
            VariableMode::Var,
            VariableKind::NORMAL_VARIABLE,
            InitializationFlag::CreatedInitialized,
            MaybeAssignedFlag::NotAssigned,
            IsStaticFlag::NotStatic,
        );
        fun_var2.allocate_to(VariableLocation::CONTEXT, 1);
        let mut fun_var3 = Variable::new(
            fun_scope.cast(),
            name,
            VariableMode::Var,
            VariableKind::NORMAL_VARIABLE,
            InitializationFlag::CreatedInitialized,
            MaybeAssignedFlag::NotAssigned,
            IsStaticFlag::NotStatic,
        );
        fun_var3.allocate_to(VariableLocation::CONTEXT, 3);
        builder
            .create_function_context(fun_scope.cast(), 3)
            .store_accumulator_in_register(reg)
            .load_context_slot(reg, fun_var1.p(), 0)
            .store_context_slot(reg, fun_var1.p(), 0)
            .load_context_slot(reg, fun_var2.p(), 0)
            .store_context_slot(reg, fun_var3.p(), 0)
            .push_context(reg)
            .load_context_slot(Register::current_context(), fun_var1.p(), 0)
            .store_context_slot(Register::current_context(), fun_var1.p(), 0)
            .load_context_slot(Register::current_context(), fun_var2.p(), 0)
            .store_context_slot(Register::current_context(), fun_var3.p(), 0)
            .pop_context(reg);
        let scope_info2 = factory.new_scope_info::<Isolate>(0, AllocationType::Old);
        let flags2 = ScopeInfoFlags::new().with_has_context_cells(false);
        scope_info2.set_flags(flags2, RELAXED_STORE);
        scope_info2.set_context_local_count(0);
        scope_info2.set_parameter_count(0);
        scope_info2.set_position_info_start(0);
        scope_info2.set_position_info_end(0);
        rt::local!(
            fun_scope2 = DeclarationScope::construct_with_scope_type(
                self.zone(),
                ScopeType::FUNCTION_SCOPE,
                ast_factory,
                scope_info2
            )
        );
        fun_scope2.set_has_non_simple_parameters();
        let mut fun2_var1 = Variable::new(
            fun_scope2.cast(),
            name,
            VariableMode::Var,
            VariableKind::NORMAL_VARIABLE,
            InitializationFlag::CreatedInitialized,
            MaybeAssignedFlag::NotAssigned,
            IsStaticFlag::NotStatic,
        );
        fun2_var1.allocate_to(VariableLocation::CONTEXT, 1);
        fun2_var1.set_maybe_assigned_2();
        builder
            .create_function_context(fun_scope2.cast(), 1)
            .store_accumulator_in_register(reg)
            .load_context_slot(reg, fun2_var1.p(), 0)
            .push_context(reg)
            .load_context_slot(Register::current_context(), fun2_var1.p(), 0)
            .pop_context(reg);
        let scope_info3 = factory.new_scope_info::<Isolate>(0, AllocationType::Old);
        let flags3 = ScopeInfoFlags::new().with_is_hoisted_in_context(true);
        scope_info3.set_flags(flags3, RELAXED_STORE);
        scope_info3.set_context_local_count(0);
        scope_info3.set_parameter_count(0);
        scope_info3.set_position_info_start(0);
        scope_info3.set_position_info_end(0);
        rt::local!(
            fun_scope3 = DeclarationScope::construct_with_scope_type(
                self.zone(),
                ScopeType::FUNCTION_SCOPE,
                ast_factory,
                scope_info3
            )
        );
        expect_true!(
            fun_scope3.is_hoisted_in_context(),
            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc",
            c"fun_scope3.is_hoisted_in_context()",
            228
        );
        let flags4 = ScopeInfoFlags::new().with_is_hoisted_in_context(false);
        scope_info3.set_flags(flags4, RELAXED_STORE);
        rt::local!(
            fun_scope4 = DeclarationScope::construct_with_scope_type(
                self.zone(),
                ScopeType::FUNCTION_SCOPE,
                ast_factory,
                scope_info3
            )
        );
        expect_false!(
            fun_scope4.is_hoisted_in_context(),
            c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc",
            c"fun_scope4.is_hoisted_in_context()",
            234
        );
        // Emit load / store property operations.
        builder
            .load_named_property(reg, name, load_slot.to_int())
            .load_named_property_from_super(reg, name, load_slot.to_int())
            .load_keyed_property(reg, keyed_load_slot.to_int())
            .load_enumerated_keyed_property(reg, reg, reg, keyed_load_slot.to_int())
            .set_named_property_ast_raw_string(reg, name, sloppy_store_slot.to_int(), LanguageMode::Sloppy)
            .set_keyed_property(reg, reg, sloppy_keyed_store_slot.to_int(), LanguageMode::Sloppy)
            .set_named_property_ast_raw_string(reg, name, strict_store_slot.to_int(), LanguageMode::Strict)
            .set_keyed_property(reg, reg, strict_keyed_store_slot.to_int(), LanguageMode::Strict)
            .define_named_own_property(reg, name, define_named_own_slot.to_int())
            .define_named_own_property_in_literal(reg, name, define_named_own_slot.to_int())
            .define_keyed_own_property(
                reg,
                reg,
                DefineKeyedOwnPropertyFlags::from_flag_define_keyed_own_property_flag(
                    DefineKeyedOwnPropertyFlag::NoFlags,
                ),
                define_named_own_slot.to_int(),
            )
            .store_in_array_literal(reg, reg, store_array_element_slot.to_int())
            .get_private_field(reg, 0, 0, reg, 0)
            .set_private_field(reg, 0, 0, reg, 0);
        // Emit Iterator-protocol operations
        builder.get_iterator(reg, load_slot.to_int(), call_slot.to_int());
        builder.for_of_next(reg, reg, 1);
        builder.array_destructure(pair, 2);
        // Emit load / store lookup slots.
        builder
            .load_lookup_slot(name, TypeofMode::NotInside)
            .load_lookup_slot(name, TypeofMode::Inside)
            .store_lookup_slot(name, LanguageMode::Sloppy, LookupHoistingMode::Normal)
            .store_lookup_slot(name, LanguageMode::Sloppy, LookupHoistingMode::LegacySloppy)
            .store_lookup_slot(name, LanguageMode::Strict, LookupHoistingMode::Normal);
        // Emit load / store lookup slots with context fast paths.
        builder
            .load_lookup_context_slot(name, TypeofMode::NotInside, ContextMode::NoContextCells, 1, 0)
            .load_lookup_context_slot(name, TypeofMode::Inside, ContextMode::NoContextCells, 1, 0)
            .load_lookup_context_slot(name, TypeofMode::NotInside, ContextMode::HasContextCells, 1, 0)
            .load_lookup_context_slot(name, TypeofMode::Inside, ContextMode::HasContextCells, 1, 0);
        // Emit load / store lookup slots with global fast paths.
        builder.load_lookup_global_slot(name, TypeofMode::NotInside, 1, 0).load_lookup_global_slot(
            name,
            TypeofMode::Inside,
            1,
            0,
        );
        // Emit closure operations.
        builder.create_closure(0, 1, CreateClosureFlags::encode(false) as i32);
        // Emit create context operation.
        builder.create_block_context(scope.cast());
        builder.create_catch_context(reg, scope.cast());
        builder.create_function_context(scope.cast(), 1);
        builder.create_eval_context(scope.cast(), 1);
        builder.create_with_context(reg, scope.cast());
        // Emit literal creation operations.
        builder.create_regexp_literal(ast_factory.get_one_byte_string_str(c"a".p()), 0, 0);
        builder.create_array_literal(0, 0, 0);
        builder.create_object_literal(0, 0, 0);
        // Emit tagged template operations.
        builder.get_template_object(0, 0);
        // Call operations.
        builder
            .call_any_receiver(reg, reg_list, 1)
            .call_property(reg, reg_list, 1)
            .call_property(reg, single, 1)
            .call_property(reg, pair, 1)
            .call_property(reg, triple, 1)
            .call_undefined_receiver(reg, reg_list, 1)
            .call_undefined_receiver(reg, empty, 1)
            .call_undefined_receiver(reg, single, 1)
            .call_undefined_receiver(reg, pair, 1)
            .call_runtime_with_arg(FunctionId::IsArray, reg)
            .call_runtime_for_pair(FunctionId::LoadLookupSlotForCall, reg_list, pair)
            .call_js_runtime(ContextField::PROMISE_THEN_INDEX as i32, reg_list)
            .call_with_spread(reg, reg_list, 1);
        // Emit binary operator invocations.
        builder
            .binary_operation(TokenValue::Add, reg, FEEDBACK_IS_EMBEDDED)
            .binary_operation(TokenValue::Sub, reg, FEEDBACK_IS_EMBEDDED)
            .binary_operation(TokenValue::Mul, reg, FEEDBACK_IS_EMBEDDED)
            .binary_operation(TokenValue::Div, reg, FEEDBACK_IS_EMBEDDED)
            .binary_operation(TokenValue::Mod, reg, FEEDBACK_IS_EMBEDDED)
            .binary_operation(TokenValue::Exp, reg, FEEDBACK_IS_EMBEDDED);
        builder.add_string_constant_internalize(
            TokenValue::Add,
            reg,
            1,
            AddStringConstantAndInternalizeVariant::LhsIsStringConstant,
        );
        // Emit bitwise operator invocations
        builder
            .binary_operation(TokenValue::BitOr, reg, FEEDBACK_IS_EMBEDDED)
            .binary_operation(TokenValue::BitXor, reg, FEEDBACK_IS_EMBEDDED)
            .binary_operation(TokenValue::BitAnd, reg, FEEDBACK_IS_EMBEDDED);
        // Emit shift operator invocations
        builder
            .binary_operation(TokenValue::Shl, reg, FEEDBACK_IS_EMBEDDED)
            .binary_operation(TokenValue::Sar, reg, FEEDBACK_IS_EMBEDDED)
            .binary_operation(TokenValue::Shr, reg, FEEDBACK_IS_EMBEDDED);
        // Emit Smi binary operations.
        builder
            .binary_operation_smi_literal(TokenValue::Add, Smi::from_int(42), FEEDBACK_IS_EMBEDDED)
            .binary_operation_smi_literal(TokenValue::Sub, Smi::from_int(42), FEEDBACK_IS_EMBEDDED)
            .binary_operation_smi_literal(TokenValue::Mul, Smi::from_int(42), FEEDBACK_IS_EMBEDDED)
            .binary_operation_smi_literal(TokenValue::Div, Smi::from_int(42), FEEDBACK_IS_EMBEDDED)
            .binary_operation_smi_literal(TokenValue::Mod, Smi::from_int(42), FEEDBACK_IS_EMBEDDED)
            .binary_operation_smi_literal(TokenValue::Exp, Smi::from_int(42), FEEDBACK_IS_EMBEDDED)
            .binary_operation_smi_literal(TokenValue::BitOr, Smi::from_int(42), FEEDBACK_IS_EMBEDDED)
            .binary_operation_smi_literal(TokenValue::BitXor, Smi::from_int(42), FEEDBACK_IS_EMBEDDED)
            .binary_operation_smi_literal(TokenValue::BitAnd, Smi::from_int(42), FEEDBACK_IS_EMBEDDED)
            .binary_operation_smi_literal(TokenValue::Shl, Smi::from_int(42), FEEDBACK_IS_EMBEDDED)
            .binary_operation_smi_literal(TokenValue::Sar, Smi::from_int(42), FEEDBACK_IS_EMBEDDED)
            .binary_operation_smi_literal(TokenValue::Shr, Smi::from_int(42), FEEDBACK_IS_EMBEDDED);
        // Emit unary and count operator invocations.
        builder
            .unary_operation(TokenValue::Inc, FEEDBACK_IS_EMBEDDED)
            .unary_operation(TokenValue::Dec, FEEDBACK_IS_EMBEDDED)
            .unary_operation(TokenValue::Add, 1)
            .unary_operation(TokenValue::Sub, FEEDBACK_IS_EMBEDDED)
            .unary_operation(TokenValue::BitNot, FEEDBACK_IS_EMBEDDED);
        // Emit unary operator invocations.
        builder.logical_not(ToBooleanMode::ConvertToBoolean).logical_not(ToBooleanMode::AlreadyBoolean).type_of(1);
        // Emit delete
        builder.delete(reg, LanguageMode::Sloppy).delete(reg, LanguageMode::Strict);
        // Emit construct.
        builder.construct(reg, reg_list, 1).construct_with_spread(reg, reg_list, 1).construct_forward_all_args(reg, 1);
        // Emit test operator invocations.
        builder
            .compare_operation(TokenValue::Eq, reg, FEEDBACK_IS_EMBEDDED)
            .compare_operation(TokenValue::EqStrict, reg, FEEDBACK_IS_EMBEDDED)
            .compare_operation(TokenValue::LessThan, reg, FEEDBACK_IS_EMBEDDED)
            .compare_operation(TokenValue::GreaterThan, reg, FEEDBACK_IS_EMBEDDED)
            .compare_operation(TokenValue::LessThanEq, reg, FEEDBACK_IS_EMBEDDED)
            .compare_operation(TokenValue::GreaterThanEq, reg, FEEDBACK_IS_EMBEDDED)
            .compare_type_of(LiteralFlag::Number)
            .compare_operation(TokenValue::InstanceOf, reg, 2)
            .compare_operation(TokenValue::In, reg, 3)
            .compare_reference(reg)
            .compare_undetectable()
            .compare_undefined()
            .compare_null();
        // Emit conversion operator invocations.
        builder
            .to_number(1)
            .to_numeric(1)
            .to_object(reg)
            .to_name()
            .to_string()
            .to_boolean(ToBooleanMode::ConvertToBoolean);
        // Emit get_super_constructor.
        builder.get_super_constructor(reg);
        // Constructor check for get_super_constructor.
        builder.throw_if_not_super_constructor(reg);
        // Hole checks.
        builder
            .throw_reference_error_if_tdz_hole(name)
            .throw_super_already_called_if_not_tdz_hole()
            .throw_super_not_called_if_tdz_hole();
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
        builder
            .jump_if_null(after_loop.p())
            .bind_bytecode_loop_header(loop_header.p())
            .jump(after_jump1.p())
            .bind(after_jump1.p())
            .jump_if_null(after_jump2.p())
            .bind(after_jump2.p())
            .jump_if_not_null(after_jump3.p())
            .bind(after_jump3.p())
            .jump_if_undefined(after_jump4.p())
            .bind(after_jump4.p())
            .jump_if_not_undefined(after_jump5.p())
            .bind(after_jump5.p())
            .jump_if_undefined_or_null(after_jump6.p())
            .bind(after_jump6.p())
            .jump_if_js_receiver(after_jump7.p())
            .bind(after_jump7.p())
            .jump_if_for_in_done(after_jump8.p(), reg, reg)
            .bind(after_jump8.p())
            .jump_if_true(ToBooleanMode::ConvertToBoolean, after_jump9.p())
            .bind(after_jump9.p())
            .jump_if_true(ToBooleanMode::AlreadyBoolean, after_jump10.p())
            .bind(after_jump10.p())
            .jump_if_false(ToBooleanMode::ConvertToBoolean, after_jump11.p())
            .bind(after_jump11.p())
            .jump_if_false(ToBooleanMode::AlreadyBoolean, after_jump12.p())
            .bind(after_jump12.p())
            .jump_loop(loop_header.p(), 0, 0, 0)
            .bind(after_loop.p());
        rt::local!(end, [BytecodeLabel; 12]);
        rt::construct_array(end.cast::<BytecodeLabel>(), rt::len(end), |e_9| *e_9.m() = BytecodeLabel::new());
        // Longer jumps with constant operands
        let mut after_jump = BytecodeLabel::new();
        builder
            .jump_if_null(after_jump.p())
            .jump(end[0].p())
            .bind(after_jump.p())
            .jump_if_true(ToBooleanMode::ConvertToBoolean, end[1].p())
            .jump_if_true(ToBooleanMode::AlreadyBoolean, end[2].p())
            .jump_if_false(ToBooleanMode::ConvertToBoolean, end[3].p())
            .jump_if_false(ToBooleanMode::AlreadyBoolean, end[4].p())
            .jump_if_null(end[5].p())
            .jump_if_not_null(end[6].p())
            .jump_if_undefined(end[7].p())
            .jump_if_not_undefined(end[8].p())
            .jump_if_undefined_or_null(end[9].p())
            .load_literal_ast_raw_string(ast_factory.prototype_string())
            .jump_if_js_receiver(end[10].p())
            .jump_if_for_in_done(end[11].p(), reg, reg);
        // Emit Smi table switch bytecode.
        let jump_table = builder.allocate_jump_table(1, 0);
        builder.switch_on_smi_no_feedback(jump_table).bind_bytecode_jump_table(jump_table, 0);
        // Emit set pending message bytecode.
        builder.set_pending_message();
        // Emit throw and re-throw in it's own basic block so that the rest of the
        // code isn't omitted due to being dead.
        let mut after_throw = BytecodeLabel::new();
        let mut after_rethrow = BytecodeLabel::new();
        builder.jump_if_null(after_throw.p()).throw().bind(after_throw.p());
        builder.jump_if_null(after_rethrow.p()).re_throw().bind(after_rethrow.p());
        builder.for_in_enumerate(reg).for_in_prepare(triple, 1).for_in_next(reg, reg, pair, 1).for_in_step(reg);
        // Wide constant pool loads
        for i in 0..1024i32 {
            // Emit junk in constant pool to force wide constant pool index.
            builder.load_literal_f64(2.5321 + i as f64);
        }
        builder.load_literal(Smi::from_int(20000000));
        let wide_name = ast_factory.get_one_byte_string_str(c"var_wide_name".p());
        builder.define_keyed_own_property_in_literal(
            reg,
            reg,
            DefineKeyedOwnPropertyInLiteralFlags::from_flag_define_keyed_own_property_in_literal_flag(
                DefineKeyedOwnPropertyInLiteralFlag::NoFlags,
            ),
            0,
        );
        // Emit wide context operations.
        let mut var = Variable::new(
            scope.cast(),
            name,
            VariableMode::Var,
            VariableKind::NORMAL_VARIABLE,
            InitializationFlag::CreatedInitialized,
            MaybeAssignedFlag::NotAssigned,
            IsStaticFlag::NotStatic,
        );
        var.allocate_to(VariableLocation::CONTEXT, 1024);
        var.set_maybe_assigned_2();
        builder.load_context_slot(reg, var.p(), 0).store_context_slot(reg, var.p(), 0);
        // Emit wide load / store lookup slots.
        builder
            .load_lookup_slot(wide_name, TypeofMode::NotInside)
            .load_lookup_slot(wide_name, TypeofMode::Inside)
            .store_lookup_slot(wide_name, LanguageMode::Sloppy, LookupHoistingMode::Normal)
            .store_lookup_slot(wide_name, LanguageMode::Sloppy, LookupHoistingMode::LegacySloppy)
            .store_lookup_slot(wide_name, LanguageMode::Strict, LookupHoistingMode::Normal);
        // CreateClosureWide
        builder.create_closure(1000, 321, CreateClosureFlags::encode(false) as i32);
        // Emit wide variant of literal creation operations.
        builder
            .create_regexp_literal(ast_factory.get_one_byte_string_str(c"wide_literal".p()), 0, 0)
            .create_array_literal(0, 0, 0)
            .create_empty_array_literal(0)
            .create_array_from_iterable()
            .create_object_literal(0, 0, 0)
            .create_empty_object_literal()
            .clone_object(reg, 0, 0);
        // Emit load and store operations for module variables.
        builder
            .load_module_variable(-1, 42)
            .load_module_variable(0, 42)
            .load_module_variable(1, 42)
            .store_module_variable(-1, 42)
            .store_module_variable(0, 42)
            .store_module_variable(1, 42);
        // Emit generator operations.
        // We have to skip over suspend because it returns and marks the remaining
        // bytecode dead.
        let mut after_suspend = BytecodeLabel::new();
        builder
            .jump_if_true(ToBooleanMode::AlreadyBoolean, after_suspend.p())
            .suspend_generator(reg, reg_list, 0)
            .bind(after_suspend.p())
            .resume_generator(reg, reg_list);
        let gen_jump_table = builder.allocate_jump_table(1, 0);
        builder.switch_on_generator_state(reg, gen_jump_table).bind_bytecode_jump_table(gen_jump_table, 0);
        // Intrinsics handled by the interpreter.
        builder.call_runtime_with_args(FunctionId::InlineAsyncFunctionReject, reg_list);
        // Emit debugger bytecode.
        builder.debugger();
        // Emit set_prototype_properties bytecode.
        builder.set_prototype_properties(0, 0);
        // Emit abort bytecode.
        let mut after_abort = BytecodeLabel::new();
        builder.jump_if_null(after_abort.p()).abort(AbortReason::OperandIsASmi).bind(after_abort.p());
        // Insert dummy ops to force longer jumps.
        for _ in 0..256i32 {
            builder.debugger();
        }
        // Emit block counter increments.
        builder.inc_block_counter(0);
        // Bind labels for long jumps at the very end.
        let mut i: usize = 0;
        while i < rt::len(end) {
            builder.bind(end.cast::<BytecodeLabel>().add(i));
            i += 1;
        }
        // Return must be the last instruction.
        builder.return_();
        // Generate BytecodeArray.
        ast_factory.internalize(InternalTestWithIsolate::isolate(self));
        let the_array = <DirectHandle<BytecodeArray>>::from_handle(
            builder.to_bytecode_array(InternalTestWithIsolate::isolate(self)),
        );
        check_eq!(
            the_array.frame_size(),
            builder.total_register_count().wrapping_mul(SYSTEM_POINTER_SIZE),
            c"the_array->frame_size() == builder.total_register_count() * kSystemPointerSize"
        );
        // Build scorecard of bytecodes encountered in the BytecodeArray.
        rt::scoped!(vector<i32, allocator<i32>>, scorecard = vector::<i32, allocator<i32>>::with_n((Bytecodes::to_byte(Bytecode::LAST) as i32 + 1) as usize));
        let mut final_bytecode = Bytecode::LdaZero;
        let mut i: i32 = 0;
        while i < the_array.length() {
            let mut code = the_array.get(i);
            let p = scorecard.index_mut(code as usize);
            *p.m() = (*p).wrapping_add(1);
            final_bytecode = Bytecodes::from_byte(code);
            let mut operand_scale = operand_scale::SINGLE;
            let mut prefix_offset: i32 = 0;
            if Bytecodes::is_prefix_scaling_bytecode(final_bytecode) {
                operand_scale = Bytecodes::prefix_bytecode_to_operand_scale(final_bytecode);
                prefix_offset = 1;
                code = the_array.get(i + 1);
                let p_2 = scorecard.index_mut(code as usize);
                *p_2.m() = (*p_2).wrapping_add(1);
                final_bytecode = Bytecodes::from_byte(code);
            }
            i = i.wrapping_add(prefix_offset.wrapping_add(Bytecodes::size(final_bytecode, operand_scale)));
        }
        // Insert entry for illegal bytecode as this is never willingly emitted.
        *scorecard.index_mut(Bytecodes::to_byte(Bytecode::Illegal) as usize).m() = 1;
        // This bytecode is too inconvenient to test manually.
        *scorecard.index_mut(Bytecodes::to_byte(Bytecode::FindNonDefaultConstructorOrConstruct) as usize).m() = 1;
        // Check return occurs at the end and only once in the BytecodeArray.
        let _cmp = matches!(final_bytecode, Bytecode::Return);
        rt::check!(_cmp, v8_fatal, c"final_bytecode == Bytecode::kReturn");
        check_eq!(
            *scorecard.index_mut(Bytecodes::to_byte(final_bytecode) as usize),
            1,
            c"scorecard[Bytecodes::ToByte(final_bytecode)] == 1"
        );
        if !Bytecodes::is_debug_break(Bytecode::Wide) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kWide)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::Wide) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::ExtraWide) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kExtraWide)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::ExtraWide) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::DebugBreakWide) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kDebugBreakWide)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::DebugBreakWide) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::DebugBreakExtraWide) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kDebugBreakExtraWide)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::DebugBreakExtraWide) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::DebugBreak0) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kDebugBreak0)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::DebugBreak0) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::DebugBreak1) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kDebugBreak1)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::DebugBreak1) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::DebugBreak2) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kDebugBreak2)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::DebugBreak2) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::DebugBreak3) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kDebugBreak3)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::DebugBreak3) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::DebugBreak4) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kDebugBreak4)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::DebugBreak4) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::DebugBreak5) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kDebugBreak5)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::DebugBreak5) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::DebugBreak6) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kDebugBreak6)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::DebugBreak6) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::Ldar) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kLdar)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::Ldar) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::LdaZero) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kLdaZero)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::LdaZero) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::LdaSmi) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kLdaSmi)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::LdaSmi) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::LdaUndefined) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kLdaUndefined)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::LdaUndefined) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::LdaNull) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kLdaNull)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::LdaNull) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::LdaTheHole) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kLdaTheHole)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::LdaTheHole) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::LdaTdzHole) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kLdaTdzHole)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::LdaTdzHole) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::LdaTrue) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kLdaTrue)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::LdaTrue) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::LdaFalse) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kLdaFalse)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::LdaFalse) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::LdaConstant) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kLdaConstant)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::LdaConstant) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::LdaContextSlotNoCell) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kLdaContextSlotNoCell)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::LdaContextSlotNoCell) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::LdaContextSlot) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kLdaContextSlot)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::LdaContextSlot) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::LdaImmutableContextSlot) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kLdaImmutableContextSlot)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::LdaImmutableContextSlot) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::LdaCurrentContextSlotNoCell) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kLdaCurrentContextSlotNoCell)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::LdaCurrentContextSlotNoCell) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::LdaCurrentContextSlot) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kLdaCurrentContextSlot)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::LdaCurrentContextSlot) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::LdaImmutableCurrentContextSlot) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kLdaImmutableCurrentContextSlot)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::LdaImmutableCurrentContextSlot) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::Star) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kStar)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::Star) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::Mov) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kMov)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::Mov) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::PushContext) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kPushContext)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::PushContext) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::PopContext) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kPopContext)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::PopContext) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::TestReferenceEqual) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kTestReferenceEqual)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::TestReferenceEqual) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::TestUndetectable) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kTestUndetectable)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::TestUndetectable) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::TestNull) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kTestNull)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::TestNull) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::TestUndefined) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kTestUndefined)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::TestUndefined) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::TestTypeOf) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kTestTypeOf)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::TestTypeOf) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::LdaGlobal) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kLdaGlobal)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::LdaGlobal) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::LdaGlobalInsideTypeof) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kLdaGlobalInsideTypeof)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::LdaGlobalInsideTypeof) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::StaGlobal) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kStaGlobal)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::StaGlobal) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::StaContextSlotNoCell) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kStaContextSlotNoCell)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::StaContextSlotNoCell) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::StaCurrentContextSlotNoCell) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kStaCurrentContextSlotNoCell)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::StaCurrentContextSlotNoCell) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::StaContextSlot) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kStaContextSlot)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::StaContextSlot) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::StaCurrentContextSlot) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kStaCurrentContextSlot)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::StaCurrentContextSlot) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::LdaLookupSlot) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kLdaLookupSlot)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::LdaLookupSlot) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::LdaLookupContextSlotNoCell) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kLdaLookupContextSlotNoCell)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::LdaLookupContextSlotNoCell) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::LdaLookupContextSlot) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kLdaLookupContextSlot)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::LdaLookupContextSlot) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::LdaLookupGlobalSlot) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kLdaLookupGlobalSlot)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::LdaLookupGlobalSlot) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::LdaLookupSlotInsideTypeof) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kLdaLookupSlotInsideTypeof)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::LdaLookupSlotInsideTypeof) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::LdaLookupContextSlotNoCellInsideTypeof) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kLdaLookupContextSlotNoCellInsideTypeof)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::LdaLookupContextSlotNoCellInsideTypeof) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::LdaLookupContextSlotInsideTypeof) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kLdaLookupContextSlotInsideTypeof)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::LdaLookupContextSlotInsideTypeof) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::LdaLookupGlobalSlotInsideTypeof) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kLdaLookupGlobalSlotInsideTypeof)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::LdaLookupGlobalSlotInsideTypeof) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::StaLookupSlot) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kStaLookupSlot)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::StaLookupSlot) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::GetNamedProperty) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kGetNamedProperty)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::GetNamedProperty) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::GetNamedPropertyFromSuper) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kGetNamedPropertyFromSuper)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::GetNamedPropertyFromSuper) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::GetKeyedProperty) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kGetKeyedProperty)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::GetKeyedProperty) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::GetEnumeratedKeyedProperty) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kGetEnumeratedKeyedProperty)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::GetEnumeratedKeyedProperty) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::GetPrivateField) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kGetPrivateField)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::GetPrivateField) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::LdaModuleVariable) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kLdaModuleVariable)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::LdaModuleVariable) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::StaModuleVariable) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kStaModuleVariable)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::StaModuleVariable) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::SetNamedProperty) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kSetNamedProperty)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::SetNamedProperty) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::DefineNamedOwnProperty) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kDefineNamedOwnProperty)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::DefineNamedOwnProperty) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::DefineNamedOwnPropertyInLiteral) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kDefineNamedOwnPropertyInLiteral)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::DefineNamedOwnPropertyInLiteral) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::SetKeyedProperty) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kSetKeyedProperty)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::SetKeyedProperty) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::DefineKeyedOwnProperty) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kDefineKeyedOwnProperty)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::DefineKeyedOwnProperty) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::StaInArrayLiteral) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kStaInArrayLiteral)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::StaInArrayLiteral) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::DefineKeyedOwnPropertyInLiteral) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kDefineKeyedOwnPropertyInLiteral)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::DefineKeyedOwnPropertyInLiteral) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::SetPrototypeProperties) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kSetPrototypeProperties)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::SetPrototypeProperties) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::SetPrivateField) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kSetPrivateField)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::SetPrivateField) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::Add) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kAdd)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::Add) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::Sub) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kSub)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::Sub) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::Mul) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kMul)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::Mul) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::Div) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kDiv)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::Div) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::Mod) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kMod)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::Mod) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::Exp) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kExp)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::Exp) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::BitwiseOr) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kBitwiseOr)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::BitwiseOr) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::BitwiseXor) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kBitwiseXor)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::BitwiseXor) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::BitwiseAnd) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kBitwiseAnd)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::BitwiseAnd) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::ShiftLeft) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kShiftLeft)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::ShiftLeft) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::ShiftRight) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kShiftRight)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::ShiftRight) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::ShiftRightLogical) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kShiftRightLogical)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::ShiftRightLogical) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::Add_StringConstant_Internalize) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kAdd_StringConstant_Internalize)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::Add_StringConstant_Internalize) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::AddSmi) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kAddSmi)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::AddSmi) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::SubSmi) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kSubSmi)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::SubSmi) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::MulSmi) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kMulSmi)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::MulSmi) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::DivSmi) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kDivSmi)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::DivSmi) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::ModSmi) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kModSmi)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::ModSmi) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::ExpSmi) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kExpSmi)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::ExpSmi) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::BitwiseOrSmi) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kBitwiseOrSmi)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::BitwiseOrSmi) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::BitwiseXorSmi) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kBitwiseXorSmi)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::BitwiseXorSmi) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::BitwiseAndSmi) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kBitwiseAndSmi)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::BitwiseAndSmi) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::ShiftLeftSmi) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kShiftLeftSmi)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::ShiftLeftSmi) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::ShiftRightSmi) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kShiftRightSmi)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::ShiftRightSmi) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::ShiftRightLogicalSmi) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kShiftRightLogicalSmi)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::ShiftRightLogicalSmi) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::Inc) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kInc)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::Inc) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::Dec) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kDec)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::Dec) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::Negate) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kNegate)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::Negate) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::BitwiseNot) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kBitwiseNot)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::BitwiseNot) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::ToBooleanLogicalNot) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kToBooleanLogicalNot)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::ToBooleanLogicalNot) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::LogicalNot) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kLogicalNot)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::LogicalNot) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::TypeOf) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kTypeOf)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::TypeOf) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::DeletePropertyStrict) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kDeletePropertyStrict)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::DeletePropertyStrict) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::DeletePropertySloppy) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kDeletePropertySloppy)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::DeletePropertySloppy) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::GetSuperConstructor) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kGetSuperConstructor)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::GetSuperConstructor) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::FindNonDefaultConstructorOrConstruct) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kFindNonDefaultConstructorOrConstruct)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::FindNonDefaultConstructorOrConstruct) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::CallAnyReceiver) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kCallAnyReceiver)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::CallAnyReceiver) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::CallProperty) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kCallProperty)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::CallProperty) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::CallProperty0) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kCallProperty0)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::CallProperty0) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::CallProperty1) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kCallProperty1)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::CallProperty1) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::CallProperty2) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kCallProperty2)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::CallProperty2) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::CallUndefinedReceiver) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kCallUndefinedReceiver)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::CallUndefinedReceiver) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::CallUndefinedReceiver0) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kCallUndefinedReceiver0)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::CallUndefinedReceiver0) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::CallUndefinedReceiver1) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kCallUndefinedReceiver1)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::CallUndefinedReceiver1) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::CallUndefinedReceiver2) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kCallUndefinedReceiver2)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::CallUndefinedReceiver2) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::CallWithSpread) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kCallWithSpread)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::CallWithSpread) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::CallRuntime) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kCallRuntime)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::CallRuntime) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::CallRuntimeForPair) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kCallRuntimeForPair)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::CallRuntimeForPair) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::CallJSRuntime) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kCallJSRuntime)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::CallJSRuntime) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::InvokeIntrinsic) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kInvokeIntrinsic)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::InvokeIntrinsic) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::Construct) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kConstruct)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::Construct) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::ConstructWithSpread) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kConstructWithSpread)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::ConstructWithSpread) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::ConstructForwardAllArgs) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kConstructForwardAllArgs)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::ConstructForwardAllArgs) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::TestEqual) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kTestEqual)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::TestEqual) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::TestEqualStrict) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kTestEqualStrict)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::TestEqualStrict) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::TestLessThan) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kTestLessThan)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::TestLessThan) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::TestGreaterThan) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kTestGreaterThan)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::TestGreaterThan) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::TestLessThanOrEqual) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kTestLessThanOrEqual)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::TestLessThanOrEqual) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::TestGreaterThanOrEqual) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kTestGreaterThanOrEqual)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::TestGreaterThanOrEqual) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::TestInstanceOf) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kTestInstanceOf)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::TestInstanceOf) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::TestIn) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kTestIn)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::TestIn) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::ToName) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kToName)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::ToName) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::ToNumber) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kToNumber)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::ToNumber) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::ToNumeric) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kToNumeric)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::ToNumeric) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::ToObject) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kToObject)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::ToObject) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::ToString) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kToString)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::ToString) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::ToBoolean) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kToBoolean)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::ToBoolean) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::CreateRegExpLiteral) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kCreateRegExpLiteral)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::CreateRegExpLiteral) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::CreateArrayLiteral) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kCreateArrayLiteral)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::CreateArrayLiteral) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::CreateArrayFromIterable) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kCreateArrayFromIterable)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::CreateArrayFromIterable) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::CreateEmptyArrayLiteral) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kCreateEmptyArrayLiteral)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::CreateEmptyArrayLiteral) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::CreateObjectLiteral) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kCreateObjectLiteral)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::CreateObjectLiteral) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::CreateEmptyObjectLiteral) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kCreateEmptyObjectLiteral)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::CreateEmptyObjectLiteral) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::CloneObject) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kCloneObject)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::CloneObject) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::GetTemplateObject) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kGetTemplateObject)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::GetTemplateObject) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::CreateClosure) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kCreateClosure)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::CreateClosure) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::CreateBlockContext) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kCreateBlockContext)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::CreateBlockContext) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::CreateCatchContext) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kCreateCatchContext)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::CreateCatchContext) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::CreateFunctionContext) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kCreateFunctionContext)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::CreateFunctionContext) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::CreateFunctionContextWithCells) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kCreateFunctionContextWithCells)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::CreateFunctionContextWithCells) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::CreateEvalContext) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kCreateEvalContext)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::CreateEvalContext) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::CreateWithContext) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kCreateWithContext)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::CreateWithContext) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::CreateMappedArguments) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kCreateMappedArguments)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::CreateMappedArguments) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::CreateUnmappedArguments) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kCreateUnmappedArguments)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::CreateUnmappedArguments) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::CreateRestParameter) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kCreateRestParameter)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::CreateRestParameter) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::JumpLoop) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kJumpLoop)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::JumpLoop) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::Jump) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kJump)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::Jump) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::JumpConstant) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kJumpConstant)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::JumpConstant) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::JumpIfNullConstant) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kJumpIfNullConstant)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::JumpIfNullConstant) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::JumpIfNotNullConstant) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kJumpIfNotNullConstant)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::JumpIfNotNullConstant) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::JumpIfUndefinedConstant) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kJumpIfUndefinedConstant)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::JumpIfUndefinedConstant) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::JumpIfNotUndefinedConstant) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kJumpIfNotUndefinedConstant)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::JumpIfNotUndefinedConstant) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::JumpIfUndefinedOrNullConstant) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kJumpIfUndefinedOrNullConstant)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::JumpIfUndefinedOrNullConstant) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::JumpIfTrueConstant) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kJumpIfTrueConstant)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::JumpIfTrueConstant) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::JumpIfFalseConstant) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kJumpIfFalseConstant)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::JumpIfFalseConstant) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::JumpIfJSReceiverConstant) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kJumpIfJSReceiverConstant)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::JumpIfJSReceiverConstant) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::JumpIfForInDoneConstant) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kJumpIfForInDoneConstant)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::JumpIfForInDoneConstant) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::JumpIfToBooleanTrueConstant) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kJumpIfToBooleanTrueConstant)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::JumpIfToBooleanTrueConstant) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::JumpIfToBooleanFalseConstant) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kJumpIfToBooleanFalseConstant)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::JumpIfToBooleanFalseConstant) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::JumpIfToBooleanTrue) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kJumpIfToBooleanTrue)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::JumpIfToBooleanTrue) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::JumpIfToBooleanFalse) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kJumpIfToBooleanFalse)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::JumpIfToBooleanFalse) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::JumpIfTrue) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kJumpIfTrue)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::JumpIfTrue) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::JumpIfFalse) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kJumpIfFalse)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::JumpIfFalse) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::JumpIfNull) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kJumpIfNull)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::JumpIfNull) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::JumpIfNotNull) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kJumpIfNotNull)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::JumpIfNotNull) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::JumpIfUndefined) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kJumpIfUndefined)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::JumpIfUndefined) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::JumpIfNotUndefined) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kJumpIfNotUndefined)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::JumpIfNotUndefined) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::JumpIfUndefinedOrNull) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kJumpIfUndefinedOrNull)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::JumpIfUndefinedOrNull) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::JumpIfJSReceiver) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kJumpIfJSReceiver)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::JumpIfJSReceiver) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::JumpIfForInDone) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kJumpIfForInDone)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::JumpIfForInDone) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::SwitchOnSmiNoFeedback) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kSwitchOnSmiNoFeedback)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::SwitchOnSmiNoFeedback) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::ForInEnumerate) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kForInEnumerate)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::ForInEnumerate) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::ForInPrepare) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kForInPrepare)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::ForInPrepare) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::ForInNext) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kForInNext)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::ForInNext) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::ForInStep) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kForInStep)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::ForInStep) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::ForOfNext) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kForOfNext)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::ForOfNext) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::SetPendingMessage) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kSetPendingMessage)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::SetPendingMessage) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::Throw) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kThrow)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::Throw) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::ReThrow) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kReThrow)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::ReThrow) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::Return) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kReturn)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::Return) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::ThrowReferenceErrorIfTdzHole) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kThrowReferenceErrorIfTdzHole)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::ThrowReferenceErrorIfTdzHole) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::ThrowSuperNotCalledIfTdzHole) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kThrowSuperNotCalledIfTdzHole)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::ThrowSuperNotCalledIfTdzHole) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::ThrowSuperAlreadyCalledIfNotTdzHole) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kThrowSuperAlreadyCalledIfNotTdzHole)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::ThrowSuperAlreadyCalledIfNotTdzHole) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::ThrowIfNotSuperConstructor) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kThrowIfNotSuperConstructor)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::ThrowIfNotSuperConstructor) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::SwitchOnGeneratorState) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kSwitchOnGeneratorState)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::SwitchOnGeneratorState) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::SuspendGenerator) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kSuspendGenerator)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::SuspendGenerator) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::ResumeGenerator) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kResumeGenerator)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::ResumeGenerator) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::GetIterator) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kGetIterator)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::GetIterator) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::ArrayDestructure) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kArrayDestructure)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::ArrayDestructure) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::Debugger) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kDebugger)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::Debugger) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::IncBlockCounter) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kIncBlockCounter)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::IncBlockCounter) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::Abort) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kAbort)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::Abort) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::Star15) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kStar15)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::Star15) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::Star14) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kStar14)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::Star14) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::Star13) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kStar13)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::Star13) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::Star12) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kStar12)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::Star12) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::Star11) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kStar11)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::Star11) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::Star10) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kStar10)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::Star10) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::Star9) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kStar9)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::Star9) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::Star8) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kStar8)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::Star8) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::Star7) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kStar7)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::Star7) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::Star6) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kStar6)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::Star6) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::Star5) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kStar5)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::Star5) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::Star4) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kStar4)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::Star4) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::Star3) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kStar3)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::Star3) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::Star2) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kStar2)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::Star2) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::Star1) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kStar1)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::Star1) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::Star0) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kStar0)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::Star0) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !Bytecodes::is_debug_break(Bytecode::Illegal) {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_i32(c"scorecard[Bytecodes::ToByte(Bytecode::kIllegal)]".p(), c"1".p(), scorecard.index_mut(Bytecodes::to_byte(Bytecode::Illegal) as usize), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                        630,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BytecodeArrayBuilderTest".p(), rt::zeroed!(allocator<i8>))).0), c"AllBytecodesGenerated".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 35)).0), get_type_id_bytecode_array_builder_test(), SuiteApiResolver::<BytecodeArrayBuilderTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(), 35), SuiteApiResolver::<BytecodeArrayBuilderTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(), 35), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBytecodeArrayBuilderTestAllBytecodesGeneratedTest>(TestFactoryImpl::<BytecodeArrayBuilderTestAllBytecodesGeneratedTest>::new_bytecode_array_builder_test_all_bytecodes_generated_test())).0).release().cast())
    };
}

impl BytecodeArrayBuilderTestAllBytecodesGeneratedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BytecodeArrayBuilderTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BYTECODE_ARRAY_BUILDER_TEST_ALL_BYTECODES_GENERATED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BytecodeArrayBuilderTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: BytecodeArrayBuilderTestAllBytecodesGeneratedTestVtable {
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
pub struct BytecodeArrayBuilderTestFrameSizesLookGoodTest {
    pub base: BytecodeArrayBuilderTest,
}

rt::derives!(BytecodeArrayBuilderTestFrameSizesLookGoodTest, base: BytecodeArrayBuilderTest);

impl BytecodeArrayBuilderTestFrameSizesLookGoodTest {
    pub unsafe fn test_body(&self) {
        for locals in 0..5i32 {
            for temps in 0..3i32 {
                rt::object!(
                    builder = BytecodeArrayBuilder::construct_with_zone(
                        self.zone(),
                        1,
                        locals,
                        Ptr::null(),
                        RecordingMode::RECORD_SOURCE_POSITIONS
                    )
                );
                let allocator = builder.register_allocator_mut();
                for i in 0..locals {
                    builder.load_literal(Smi::zero());
                    builder.store_accumulator_in_register(Register::new(i));
                }
                for _ in 0..temps {
                    let temp = allocator.new_register();
                    builder.load_literal(Smi::zero());
                    builder.store_accumulator_in_register(temp);
                    // Ensure temporaries are used so not optimized away by the
                    // register optimizer.
                    builder.to_name().store_accumulator_in_register(temp);
                }
                builder.return_();
                let the_array = <DirectHandle<BytecodeArray>>::from_handle(
                    builder.to_bytecode_array(InternalTestWithIsolate::isolate(self)),
                );
                let total_registers = locals + temps;
                check_eq!(
                    the_array.frame_size(),
                    total_registers * SYSTEM_POINTER_SIZE,
                    c"the_array->frame_size() == total_registers * kSystemPointerSize"
                );
            }
        }
    }
}

pub static BYTECODE_ARRAY_BUILDER_TEST_FRAME_SIZES_LOOK_GOOD_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_bytecode_array_builder_test_frame_sizes_look_good_test_test_info() {
    *BYTECODE_ARRAY_BUILDER_TEST_FRAME_SIZES_LOOK_GOOD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BytecodeArrayBuilderTest".p(), rt::zeroed!(allocator<i8>))).0), c"FrameSizesLookGood".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 634)).0), get_type_id_bytecode_array_builder_test(), SuiteApiResolver::<BytecodeArrayBuilderTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(), 634), SuiteApiResolver::<BytecodeArrayBuilderTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(), 634), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBytecodeArrayBuilderTestFrameSizesLookGoodTest>(TestFactoryImpl::<BytecodeArrayBuilderTestFrameSizesLookGoodTest>::new_bytecode_array_builder_test_frame_sizes_look_good_test())).0).release().cast())
    };
}

impl BytecodeArrayBuilderTestFrameSizesLookGoodTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BytecodeArrayBuilderTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BYTECODE_ARRAY_BUILDER_TEST_FRAME_SIZES_LOOK_GOOD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BytecodeArrayBuilderTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: BytecodeArrayBuilderTestFrameSizesLookGoodTestVtable {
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
pub struct BytecodeArrayBuilderTestRegisterValuesTest {
    pub base: BytecodeArrayBuilderTest,
}

rt::derives!(BytecodeArrayBuilderTestRegisterValuesTest, base: BytecodeArrayBuilderTest);

impl BytecodeArrayBuilderTestRegisterValuesTest {
    pub unsafe fn test_body(&self) {
        let index: i32 = 1;
        let the_register = Register::new(index);
        check_eq!(the_register.index(), index, c"the_register.index() == index");
        let actual_operand = the_register.to_operand();
        let actual_index = Register::from_operand(actual_operand).index();
        check_eq!(actual_index, index, c"actual_index == index");
    }
}

pub static BYTECODE_ARRAY_BUILDER_TEST_REGISTER_VALUES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_bytecode_array_builder_test_register_values_test_test_info() {
    *BYTECODE_ARRAY_BUILDER_TEST_REGISTER_VALUES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BytecodeArrayBuilderTest".p(), rt::zeroed!(allocator<i8>))).0), c"RegisterValues".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 661)).0), get_type_id_bytecode_array_builder_test(), SuiteApiResolver::<BytecodeArrayBuilderTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(), 661), SuiteApiResolver::<BytecodeArrayBuilderTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(), 661), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBytecodeArrayBuilderTestRegisterValuesTest>(TestFactoryImpl::<BytecodeArrayBuilderTestRegisterValuesTest>::new_bytecode_array_builder_test_register_values_test())).0).release().cast())
    };
}

impl BytecodeArrayBuilderTestRegisterValuesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BytecodeArrayBuilderTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BYTECODE_ARRAY_BUILDER_TEST_REGISTER_VALUES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BytecodeArrayBuilderTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: BytecodeArrayBuilderTestRegisterValuesTestVtable {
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
pub struct BytecodeArrayBuilderTestParametersTest {
    pub base: BytecodeArrayBuilderTest,
}

rt::derives!(BytecodeArrayBuilderTestParametersTest, base: BytecodeArrayBuilderTest);

impl BytecodeArrayBuilderTestParametersTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            builder = BytecodeArrayBuilder::construct_with_zone(
                self.zone(),
                10,
                0,
                Ptr::null(),
                RecordingMode::RECORD_SOURCE_POSITIONS
            )
        );
        let receiver = builder.receiver();
        let param8 = builder.parameter(8);
        check_eq!(receiver.index().wrapping_sub(param8.index()), 9, c"receiver.index() - param8.index() == 9");
    }
}

pub static BYTECODE_ARRAY_BUILDER_TEST_PARAMETERS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_bytecode_array_builder_test_parameters_test_test_info() {
    *BYTECODE_ARRAY_BUILDER_TEST_PARAMETERS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BytecodeArrayBuilderTest".p(), rt::zeroed!(allocator<i8>))).0), c"Parameters".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 672)).0), get_type_id_bytecode_array_builder_test(), SuiteApiResolver::<BytecodeArrayBuilderTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(), 672), SuiteApiResolver::<BytecodeArrayBuilderTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(), 672), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBytecodeArrayBuilderTestParametersTest>(TestFactoryImpl::<BytecodeArrayBuilderTestParametersTest>::new_bytecode_array_builder_test_parameters_test())).0).release().cast())
    };
}

impl BytecodeArrayBuilderTestParametersTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BytecodeArrayBuilderTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BYTECODE_ARRAY_BUILDER_TEST_PARAMETERS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BytecodeArrayBuilderTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: BytecodeArrayBuilderTestParametersTestVtable {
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
pub struct BytecodeArrayBuilderTestConstantsTest {
    pub base: BytecodeArrayBuilderTest,
}

rt::derives!(BytecodeArrayBuilderTestConstantsTest, base: BytecodeArrayBuilderTest);

impl BytecodeArrayBuilderTestConstantsTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            builder = BytecodeArrayBuilder::construct_with_zone(
                self.zone(),
                1,
                0,
                Ptr::null(),
                RecordingMode::RECORD_SOURCE_POSITIONS
            )
        );
        rt::object!(
            ast_factory = AstValueFactory::construct(
                self.zone(),
                InternalTestWithIsolate::isolate(self).ast_string_constants(),
                HashSeed::from_isolate(InternalTestWithIsolate::isolate(self))
            )
        );
        let heap_num_1: f64 = 3.14;
        let heap_num_2: f64 = 5.2;
        let nan: f64 = f64::NAN;
        let string = ast_factory.get_one_byte_string_str(c"foo".p());
        let string_copy = ast_factory.get_one_byte_string_str(c"foo".p());
        builder
            .load_literal_f64(heap_num_1)
            .load_literal_f64(heap_num_2)
            .load_literal_ast_raw_string(string)
            .load_literal_f64(heap_num_1)
            .load_literal_f64(heap_num_1)
            .load_literal_f64(nan)
            .load_literal_ast_raw_string(string_copy)
            .load_literal_f64(heap_num_2)
            .load_literal_f64(nan)
            .return_();
        ast_factory.internalize(InternalTestWithIsolate::isolate(self));
        let array = <DirectHandle<BytecodeArray>>::from_handle(
            builder.to_bytecode_array(InternalTestWithIsolate::isolate(self)),
        );
        // Should only have one entry for each identical constant.
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_u32(c"4u".p(), c"array->constant_pool()->length().value()".p(), Ptr::to(&mut 4), Ptr::to(&mut array.constant_pool().length()).value_move()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(),
                    705,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static BYTECODE_ARRAY_BUILDER_TEST_CONSTANTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_bytecode_array_builder_test_constants_test_test_info() {
    *BYTECODE_ARRAY_BUILDER_TEST_CONSTANTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BytecodeArrayBuilderTest".p(), rt::zeroed!(allocator<i8>))).0), c"Constants".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 680)).0), get_type_id_bytecode_array_builder_test(), SuiteApiResolver::<BytecodeArrayBuilderTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(), 680), SuiteApiResolver::<BytecodeArrayBuilderTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(), 680), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBytecodeArrayBuilderTestConstantsTest>(TestFactoryImpl::<BytecodeArrayBuilderTestConstantsTest>::new_bytecode_array_builder_test_constants_test())).0).release().cast())
    };
}

impl BytecodeArrayBuilderTestConstantsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BytecodeArrayBuilderTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BYTECODE_ARRAY_BUILDER_TEST_CONSTANTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BytecodeArrayBuilderTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: BytecodeArrayBuilderTestConstantsTestVtable {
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
pub struct BytecodeArrayBuilderTestForwardJumpsTest {
    pub base: BytecodeArrayBuilderTest,
}

rt::derives!(BytecodeArrayBuilderTestForwardJumpsTest, base: BytecodeArrayBuilderTest);

impl BytecodeArrayBuilderTestForwardJumpsTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            builder = BytecodeArrayBuilder::construct_with_zone(
                self.zone(),
                1,
                1,
                Ptr::null(),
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
        builder
            .jump_if_null(after_jump_near0.p())
            .jump(near0.p())
            .bind(after_jump_near0.p())
            .compare_operation(TokenValue::Eq, reg, FEEDBACK_IS_EMBEDDED)
            .jump_if_true(ToBooleanMode::AlreadyBoolean, near1.p())
            .compare_operation(TokenValue::Eq, reg, FEEDBACK_IS_EMBEDDED)
            .jump_if_false(ToBooleanMode::AlreadyBoolean, near2.p())
            .binary_operation(TokenValue::Add, reg, FEEDBACK_IS_EMBEDDED)
            .jump_if_true(ToBooleanMode::ConvertToBoolean, near3.p())
            .binary_operation(TokenValue::Add, reg, FEEDBACK_IS_EMBEDDED)
            .jump_if_false(ToBooleanMode::ConvertToBoolean, near4.p())
            .bind(near0.p())
            .bind(near1.p())
            .bind(near2.p())
            .bind(near3.p())
            .bind(near4.p())
            .jump_if_null(after_jump_far0.p())
            .jump(far0.p())
            .bind(after_jump_far0.p())
            .compare_operation(TokenValue::Eq, reg, FEEDBACK_IS_EMBEDDED)
            .jump_if_true(ToBooleanMode::AlreadyBoolean, far1.p())
            .compare_operation(TokenValue::Eq, reg, FEEDBACK_IS_EMBEDDED)
            .jump_if_false(ToBooleanMode::AlreadyBoolean, far2.p())
            .binary_operation(TokenValue::Add, reg, FEEDBACK_IS_EMBEDDED)
            .jump_if_true(ToBooleanMode::ConvertToBoolean, far3.p())
            .binary_operation(TokenValue::Add, reg, FEEDBACK_IS_EMBEDDED)
            .jump_if_false(ToBooleanMode::ConvertToBoolean, far4.p());
        for _ in 0..FAR_JUMP_DISTANCE - 22 {
            builder.debugger();
        }
        builder.bind(far0.p()).bind(far1.p()).bind(far2.p()).bind(far3.p()).bind(far4.p());
        builder.return_();
        let array = builder.to_bytecode_array(InternalTestWithIsolate::isolate(self));
        // DCHECK_EQ(array->length(), 48 + FAR_JUMP_DISTANCE - 22 + 1);
        rt::object!(iterator = BytecodeArrayIterator::construct(array, 0));
        // Ignore jump_if_null operation.
        iterator.advance();
        let _cmp = matches!(iterator.current_bytecode(), Bytecode::Jump);
        rt::check!(_cmp, v8_fatal, c"iterator.current_bytecode() == Bytecode::kJump");
        check_eq_3!(iterator.get_unsigned_immediate_operand(0), 22, c"iterator.GetUnsignedImmediateOperand(0) == 22");
        iterator.advance();
        // Ignore compare operation.
        iterator.advance();
        let _cmp = matches!(iterator.current_bytecode(), Bytecode::JumpIfTrue);
        rt::check!(_cmp, v8_fatal, c"iterator.current_bytecode() == Bytecode::kJumpIfTrue");
        check_eq_3!(iterator.get_unsigned_immediate_operand(0), 17, c"iterator.GetUnsignedImmediateOperand(0) == 17");
        iterator.advance();
        // Ignore compare operation.
        iterator.advance();
        let _cmp = matches!(iterator.current_bytecode(), Bytecode::JumpIfFalse);
        rt::check!(_cmp, v8_fatal, c"iterator.current_bytecode() == Bytecode::kJumpIfFalse");
        check_eq_3!(iterator.get_unsigned_immediate_operand(0), 12, c"iterator.GetUnsignedImmediateOperand(0) == 12");
        iterator.advance();
        // Ignore add operation.
        iterator.advance();
        let _cmp = matches!(iterator.current_bytecode(), Bytecode::JumpIfToBooleanTrue);
        rt::check!(_cmp, v8_fatal, c"iterator.current_bytecode() == Bytecode::kJumpIfToBooleanTrue");
        check_eq_3!(iterator.get_unsigned_immediate_operand(0), 7, c"iterator.GetUnsignedImmediateOperand(0) == 7");
        iterator.advance();
        // Ignore add operation.
        iterator.advance();
        let _cmp = matches!(iterator.current_bytecode(), Bytecode::JumpIfToBooleanFalse);
        rt::check!(_cmp, v8_fatal, c"iterator.current_bytecode() == Bytecode::kJumpIfToBooleanFalse");
        check_eq_3!(iterator.get_unsigned_immediate_operand(0), 2, c"iterator.GetUnsignedImmediateOperand(0) == 2");
        iterator.advance();
        // Ignore jump_if_null operation.
        iterator.advance();
        let _cmp = matches!(iterator.current_bytecode(), Bytecode::JumpConstant);
        rt::check!(_cmp, v8_fatal, c"iterator.current_bytecode() == Bytecode::kJumpConstant");
        let _cmp = cmp_eq_impl_lhs_object_smi(
            iterator.get_constant_for_operand(0, InternalTestWithIsolate::isolate(self)).deref_object(),
            Smi::from_int(FAR_JUMP_DISTANCE),
        );
        rt::check!(
            _cmp,
            v8_fatal,
            c"*(iterator.GetConstantForOperand(0, isolate())) == Smi::FromInt(kFarJumpDistance)"
        );
        iterator.advance();
        // Ignore compare operation.
        iterator.advance();
        let _cmp = matches!(iterator.current_bytecode(), Bytecode::JumpIfTrueConstant);
        rt::check!(_cmp, v8_fatal, c"iterator.current_bytecode() == Bytecode::kJumpIfTrueConstant");
        let _cmp = cmp_eq_impl_lhs_object_smi(
            iterator.get_constant_for_operand(0, InternalTestWithIsolate::isolate(self)).deref_object(),
            Smi::from_int(FAR_JUMP_DISTANCE - 5),
        );
        rt::check!(
            _cmp,
            v8_fatal,
            c"*(iterator.GetConstantForOperand(0, isolate())) == Smi::FromInt(kFarJumpDistance - 5)"
        );
        iterator.advance();
        // Ignore compare operation.
        iterator.advance();
        let _cmp = matches!(iterator.current_bytecode(), Bytecode::JumpIfFalseConstant);
        rt::check!(_cmp, v8_fatal, c"iterator.current_bytecode() == Bytecode::kJumpIfFalseConstant");
        let _cmp = cmp_eq_impl_lhs_object_smi(
            iterator.get_constant_for_operand(0, InternalTestWithIsolate::isolate(self)).deref_object(),
            Smi::from_int(FAR_JUMP_DISTANCE - 10),
        );
        rt::check!(
            _cmp,
            v8_fatal,
            c"*(iterator.GetConstantForOperand(0, isolate())) == Smi::FromInt(kFarJumpDistance - 10)"
        );
        iterator.advance();
        // Ignore add operation.
        iterator.advance();
        let _cmp = matches!(iterator.current_bytecode(), Bytecode::JumpIfToBooleanTrueConstant);
        rt::check!(_cmp, v8_fatal, c"iterator.current_bytecode() == Bytecode::kJumpIfToBooleanTrueConstant");
        let _cmp = cmp_eq_impl_lhs_object_smi(
            iterator.get_constant_for_operand(0, InternalTestWithIsolate::isolate(self)).deref_object(),
            Smi::from_int(FAR_JUMP_DISTANCE - 15),
        );
        rt::check!(
            _cmp,
            v8_fatal,
            c"*(iterator.GetConstantForOperand(0, isolate())) == Smi::FromInt(kFarJumpDistance - 15)"
        );
        iterator.advance();
        // Ignore add operation.
        iterator.advance();
        let _cmp = matches!(iterator.current_bytecode(), Bytecode::JumpIfToBooleanFalseConstant);
        rt::check!(_cmp, v8_fatal, c"iterator.current_bytecode() == Bytecode::kJumpIfToBooleanFalseConstant");
        let _cmp = cmp_eq_impl_lhs_object_smi(
            iterator.get_constant_for_operand(0, InternalTestWithIsolate::isolate(self)).deref_object(),
            Smi::from_int(FAR_JUMP_DISTANCE - 20),
        );
        rt::check!(
            _cmp,
            v8_fatal,
            c"*(iterator.GetConstantForOperand(0, isolate())) == Smi::FromInt(kFarJumpDistance - 20)"
        );
        iterator.advance();
    }
}

pub static BYTECODE_ARRAY_BUILDER_TEST_FORWARD_JUMPS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_bytecode_array_builder_test_forward_jumps_test_test_info() {
    *BYTECODE_ARRAY_BUILDER_TEST_FORWARD_JUMPS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BytecodeArrayBuilderTest".p(), rt::zeroed!(allocator<i8>))).0), c"ForwardJumps".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 708)).0), get_type_id_bytecode_array_builder_test(), SuiteApiResolver::<BytecodeArrayBuilderTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(), 708), SuiteApiResolver::<BytecodeArrayBuilderTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(), 708), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBytecodeArrayBuilderTestForwardJumpsTest>(TestFactoryImpl::<BytecodeArrayBuilderTestForwardJumpsTest>::new_bytecode_array_builder_test_forward_jumps_test())).0).release().cast())
    };
}

pub const FAR_JUMP_DISTANCE: i32 = 256 + 20;

impl BytecodeArrayBuilderTestForwardJumpsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BytecodeArrayBuilderTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BYTECODE_ARRAY_BUILDER_TEST_FORWARD_JUMPS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BytecodeArrayBuilderTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: BytecodeArrayBuilderTestForwardJumpsTestVtable {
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
pub struct BytecodeArrayBuilderTestBackwardJumpsTest {
    pub base: BytecodeArrayBuilderTest,
}

rt::derives!(BytecodeArrayBuilderTestBackwardJumpsTest, base: BytecodeArrayBuilderTest);

impl BytecodeArrayBuilderTestBackwardJumpsTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            builder = BytecodeArrayBuilder::construct_with_zone(
                self.zone(),
                1,
                1,
                Ptr::null(),
                RecordingMode::RECORD_SOURCE_POSITIONS
            )
        );
        let mut end = BytecodeLabel::new();
        builder.jump_if_null(end.p());
        let mut after_loop = BytecodeLabel::new();
        // Conditional jump to force the code after the JumpLoop to be live.
        // Technically this jump is illegal because it's jumping into the middle of
        // the subsequent loops, but that's ok for this unit test.
        let mut loop_header = BytecodeLoopHeader::new();
        builder
            .jump_if_null(after_loop.p())
            .bind_bytecode_loop_header(loop_header.p())
            .jump_loop(loop_header.p(), 0, 0, 0)
            .bind(after_loop.p());
        for _ in 0..42i32 {
            let mut also_after_loop = BytecodeLabel::new();
            // Conditional jump to force the code after the JumpLoop to be live.
            builder.jump_if_null(also_after_loop.p()).jump_loop(loop_header.p(), 0, 0, 0).bind(also_after_loop.p());
        }
        // Add padding to force wide backwards jumps.
        for _ in 0..256i32 {
            builder.debugger();
        }
        builder.jump_loop(loop_header.p(), 0, 0, 0);
        builder.bind(end.p());
        builder.return_();
        let array = builder.to_bytecode_array(InternalTestWithIsolate::isolate(self));
        rt::object!(iterator = BytecodeArrayIterator::construct(array, 0));
        // Ignore the jump_if_null to the end
        iterator.advance();
        // Ignore the jump_if_null to after the first JumpLoop
        iterator.advance();
        let _cmp = matches!(iterator.current_bytecode(), Bytecode::JumpLoop);
        rt::check!(_cmp, v8_fatal, c"iterator.current_bytecode() == Bytecode::kJumpLoop");
        check_eq_3!(iterator.get_unsigned_immediate_operand(0), 0, c"iterator.GetUnsignedImmediateOperand(0) == 0");
        iterator.advance();
        for i in 0..42u32 {
            // Ignore the jump_if_null to after the JumpLoop
            iterator.advance();
            let _cmp = matches!(iterator.current_bytecode(), Bytecode::JumpLoop);
            rt::check!(_cmp, v8_fatal, c"iterator.current_bytecode() == Bytecode::kJumpLoop");
            check_eq!(
                iterator.current_operand_scale(),
                operand_scale::SINGLE,
                c"iterator.current_operand_scale() == OperandScale::kSingle"
            );
            // offset of 6 (because JumpLoop takes three immediate operands and
            // jump_if_null takes 1)
            check_eq!(
                Bytecodes::number_of_operands(Bytecode::JumpLoop),
                3,
                c"Bytecodes::NumberOfOperands(Bytecode::kJumpLoop) == 3"
            );
            check_eq!(
                iterator.get_unsigned_immediate_operand(0),
                i * 6 + 6,
                c"iterator.GetUnsignedImmediateOperand(0) == i * 6 + 6"
            );
            iterator.advance();
        }
        // Check padding to force wide backwards jumps.
        for _ in 0..256i32 {
            let _cmp = matches!(iterator.current_bytecode(), Bytecode::Debugger);
            rt::check!(_cmp, v8_fatal, c"iterator.current_bytecode() == Bytecode::kDebugger");
            iterator.advance();
        }
        let _cmp = matches!(iterator.current_bytecode(), Bytecode::JumpLoop);
        rt::check!(_cmp, v8_fatal, c"iterator.current_bytecode() == Bytecode::kJumpLoop");
        check_eq!(
            iterator.current_operand_scale(),
            operand_scale::DOUBLE,
            c"iterator.current_operand_scale() == OperandScale::kDouble"
        );
        check_eq_3!(
            iterator.get_unsigned_immediate_operand(0),
            42 * 6 + 1 + 256 + 4,
            c"iterator.GetUnsignedImmediateOperand(0) == 42 * 6 + 1 + 256 + 4"
        );
        iterator.advance();
        let _cmp = matches!(iterator.current_bytecode(), Bytecode::Return);
        rt::check!(_cmp, v8_fatal, c"iterator.current_bytecode() == Bytecode::kReturn");
        iterator.advance();
        check!(iterator.done(), c"iterator.done()");
    }
}

pub static BYTECODE_ARRAY_BUILDER_TEST_BACKWARD_JUMPS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_bytecode_array_builder_test_backward_jumps_test_test_info() {
    *BYTECODE_ARRAY_BUILDER_TEST_BACKWARD_JUMPS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BytecodeArrayBuilderTest".p(), rt::zeroed!(allocator<i8>))).0), c"BackwardJumps".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 833)).0), get_type_id_bytecode_array_builder_test(), SuiteApiResolver::<BytecodeArrayBuilderTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(), 833), SuiteApiResolver::<BytecodeArrayBuilderTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(), 833), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBytecodeArrayBuilderTestBackwardJumpsTest>(TestFactoryImpl::<BytecodeArrayBuilderTestBackwardJumpsTest>::new_bytecode_array_builder_test_backward_jumps_test())).0).release().cast())
    };
}

impl BytecodeArrayBuilderTestBackwardJumpsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BytecodeArrayBuilderTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BYTECODE_ARRAY_BUILDER_TEST_BACKWARD_JUMPS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BytecodeArrayBuilderTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: BytecodeArrayBuilderTestBackwardJumpsTestVtable {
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
pub struct BytecodeArrayBuilderTestSmallSwitchTest {
    pub base: BytecodeArrayBuilderTest,
}

rt::derives!(BytecodeArrayBuilderTestSmallSwitchTest, base: BytecodeArrayBuilderTest);

impl BytecodeArrayBuilderTestSmallSwitchTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            builder = BytecodeArrayBuilder::construct_with_zone(
                self.zone(),
                1,
                1,
                Ptr::null(),
                RecordingMode::RECORD_SOURCE_POSITIONS
            )
        );
        // Small jump table that fits into the single-size constant pool
        let small_jump_table_size: i32 = 5;
        let small_jump_table_base: i32 = -2;
        let small_jump_table = builder.allocate_jump_table(small_jump_table_size, small_jump_table_base);
        builder.load_literal(Smi::from_int(7)).switch_on_smi_no_feedback(small_jump_table);
        for i in 0..small_jump_table_size {
            builder.bind_bytecode_jump_table(small_jump_table, small_jump_table_base + i).debugger();
        }
        builder.return_();
        let array = builder.to_bytecode_array(InternalTestWithIsolate::isolate(self));
        rt::object!(iterator = BytecodeArrayIterator::construct(array, 0));
        let _cmp = matches!(iterator.current_bytecode(), Bytecode::LdaSmi);
        rt::check!(_cmp, v8_fatal, c"iterator.current_bytecode() == Bytecode::kLdaSmi");
        iterator.advance();
        let _cmp = matches!(iterator.current_bytecode(), Bytecode::SwitchOnSmiNoFeedback);
        rt::check!(_cmp, v8_fatal, c"iterator.current_bytecode() == Bytecode::kSwitchOnSmiNoFeedback");
        check_eq!(
            iterator.current_operand_scale(),
            operand_scale::SINGLE,
            c"iterator.current_operand_scale() == OperandScale::kSingle"
        );
        let mut i: i32 = 0;
        let switch_end = iterator.current_offset().wrapping_add(iterator.current_bytecode_size());
        let range = iterator.get_jump_table_target_offsets();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end.p()) {
            let entry = begin.deref();
            check_eq!(
                entry.case_value,
                small_jump_table_base.wrapping_add(i),
                c"entry.case_value == small_jump_table_base + i"
            );
            check_eq!(entry.target_offset, switch_end.wrapping_add(i), c"entry.target_offset == switch_end + i");
            i = i.wrapping_add(1);
            begin.inc();
        }
        check_eq!(i, small_jump_table_size, c"i == small_jump_table_size");
        iterator.advance();
        for _ in 0..small_jump_table_size {
            let _cmp = matches!(iterator.current_bytecode(), Bytecode::Debugger);
            rt::check!(_cmp, v8_fatal, c"iterator.current_bytecode() == Bytecode::kDebugger");
            iterator.advance();
        }
        let _cmp = matches!(iterator.current_bytecode(), Bytecode::Return);
        rt::check!(_cmp, v8_fatal, c"iterator.current_bytecode() == Bytecode::kReturn");
        iterator.advance();
        check!(iterator.done(), c"iterator.done()");
    }
}

pub static BYTECODE_ARRAY_BUILDER_TEST_SMALL_SWITCH_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_bytecode_array_builder_test_small_switch_test_test_info() {
    *BYTECODE_ARRAY_BUILDER_TEST_SMALL_SWITCH_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BytecodeArrayBuilderTest".p(), rt::zeroed!(allocator<i8>))).0), c"SmallSwitch".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 900)).0), get_type_id_bytecode_array_builder_test(), SuiteApiResolver::<BytecodeArrayBuilderTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(), 900), SuiteApiResolver::<BytecodeArrayBuilderTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(), 900), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBytecodeArrayBuilderTestSmallSwitchTest>(TestFactoryImpl::<BytecodeArrayBuilderTestSmallSwitchTest>::new_bytecode_array_builder_test_small_switch_test())).0).release().cast())
    };
}

impl BytecodeArrayBuilderTestSmallSwitchTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BytecodeArrayBuilderTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BYTECODE_ARRAY_BUILDER_TEST_SMALL_SWITCH_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BytecodeArrayBuilderTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: BytecodeArrayBuilderTestSmallSwitchTestVtable {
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
pub struct BytecodeArrayBuilderTestWideSwitchTest {
    pub base: BytecodeArrayBuilderTest,
}

rt::derives!(BytecodeArrayBuilderTestWideSwitchTest, base: BytecodeArrayBuilderTest);

impl BytecodeArrayBuilderTestWideSwitchTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            builder = BytecodeArrayBuilder::construct_with_zone(
                self.zone(),
                1,
                1,
                Ptr::null(),
                RecordingMode::RECORD_SOURCE_POSITIONS
            )
        );
        // Large jump table that requires a wide Switch bytecode.
        let large_jump_table_size: i32 = 256;
        let large_jump_table_base: i32 = -10;
        let large_jump_table = builder.allocate_jump_table(large_jump_table_size, large_jump_table_base);
        builder.load_literal(Smi::from_int(7)).switch_on_smi_no_feedback(large_jump_table);
        for i in 0..large_jump_table_size {
            builder.bind_bytecode_jump_table(large_jump_table, large_jump_table_base + i).debugger();
        }
        builder.return_();
        let array = builder.to_bytecode_array(InternalTestWithIsolate::isolate(self));
        rt::object!(iterator = BytecodeArrayIterator::construct(array, 0));
        let _cmp = matches!(iterator.current_bytecode(), Bytecode::LdaSmi);
        rt::check!(_cmp, v8_fatal, c"iterator.current_bytecode() == Bytecode::kLdaSmi");
        iterator.advance();
        let _cmp = matches!(iterator.current_bytecode(), Bytecode::SwitchOnSmiNoFeedback);
        rt::check!(_cmp, v8_fatal, c"iterator.current_bytecode() == Bytecode::kSwitchOnSmiNoFeedback");
        check_eq!(
            iterator.current_operand_scale(),
            operand_scale::DOUBLE,
            c"iterator.current_operand_scale() == OperandScale::kDouble"
        );
        let mut i: i32 = 0;
        let switch_end = iterator.current_offset().wrapping_add(iterator.current_bytecode_size());
        let range = iterator.get_jump_table_target_offsets();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end.p()) {
            let entry = begin.deref();
            check_eq!(
                entry.case_value,
                large_jump_table_base.wrapping_add(i),
                c"entry.case_value == large_jump_table_base + i"
            );
            check_eq!(entry.target_offset, switch_end.wrapping_add(i), c"entry.target_offset == switch_end + i");
            i = i.wrapping_add(1);
            begin.inc();
        }
        check_eq!(i, large_jump_table_size, c"i == large_jump_table_size");
        iterator.advance();
        for _ in 0..large_jump_table_size {
            let _cmp = matches!(iterator.current_bytecode(), Bytecode::Debugger);
            rt::check!(_cmp, v8_fatal, c"iterator.current_bytecode() == Bytecode::kDebugger");
            iterator.advance();
        }
        let _cmp = matches!(iterator.current_bytecode(), Bytecode::Return);
        rt::check!(_cmp, v8_fatal, c"iterator.current_bytecode() == Bytecode::kReturn");
        iterator.advance();
        check!(iterator.done(), c"iterator.done()");
    }
}

pub static BYTECODE_ARRAY_BUILDER_TEST_WIDE_SWITCH_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_bytecode_array_builder_test_wide_switch_test_test_info() {
    *BYTECODE_ARRAY_BUILDER_TEST_WIDE_SWITCH_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BytecodeArrayBuilderTest".p(), rt::zeroed!(allocator<i8>))).0), c"WideSwitch".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 948)).0), get_type_id_bytecode_array_builder_test(), SuiteApiResolver::<BytecodeArrayBuilderTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(), 948), SuiteApiResolver::<BytecodeArrayBuilderTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/bytecode-array-builder-unittest.cc".p(), 948), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBytecodeArrayBuilderTestWideSwitchTest>(TestFactoryImpl::<BytecodeArrayBuilderTestWideSwitchTest>::new_bytecode_array_builder_test_wide_switch_test())).0).release().cast())
    };
}

impl BytecodeArrayBuilderTestWideSwitchTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BytecodeArrayBuilderTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BYTECODE_ARRAY_BUILDER_TEST_WIDE_SWITCH_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BytecodeArrayBuilderTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: BytecodeArrayBuilderTestWideSwitchTestVtable {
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
